"""``queue run`` — the poll, the loop, the exit codes (stage-1 chunk-3
plan §8, D14-D16, §10's test_queue_runner.py catalogue): ``run_once``
routes the one due step; ``run_queue`` polls through the injected
sleeper until the queue drains, a bound parks it, or an ejection or an
abort ends the run. The ruleset reads are standing answers on the
intercept runner — one helper, never per test.
"""

import json
import sqlite3
from dataclasses import replace
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from fixtures.gh_json import (
    api_ok,
    cli_json,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
)
from fixtures.git_repo import git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from fixtures.pr_watch_json import check_row, status_document

from harness.clock import Clock, FrozenClock
from harness.config import QUEUE_POLL_LIMIT, QUEUE_POLL_SECONDS, TURN_SECONDS
from harness.dispatch.ledger import connect, migrate
from harness.dispatch.orchestrator import MAIN_RED_POLL_LIMIT
from harness.gh.client import GhClient
from harness.gh.pulls import merged_pulls_argv
from harness.gh.rulesets import ruleset_detail_argv, ruleset_list_argv
from harness.logstore import EventStore
from harness.pr.merge import merge_argv
from harness.queue.landing import Ejected
from harness.queue.rows import BatchState, EntryState, QueueEntry
from harness.queue.runner import (
    Advanced,
    Finalized,
    Idle,
    Lag,
    Landed,
    run_once,
    run_queue,
)
from harness.queue.seams import QueueSeams
from harness.queue.store import (
    batch_in_flight,
    claim_build,
    enqueue,
    form_batch,
    get_batch,
    get_entry,
)
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))
_BATCH_PR = 55
_CONTEXTS = (
    "Code Quality & Linting",
    "Security & License Audit",
    "Test Execution",
    "MSRV Check",
)


def _head_of(pr: int) -> str:
    return format(pr, "040x")


class _SteppedClock:
    """A clock only the sleeper moves: each injected sleep advances the
    instant by its seconds, so a turn's age is a function of the poll
    count alone — never the wall clock."""

    def __init__(self, instant: datetime) -> None:
        self._instant = instant

    def now(self) -> datetime:
        return self._instant

    def advance(self, seconds: float) -> None:
        self._instant += timedelta(seconds=seconds)


class _Sleeper:
    """The recording sleeper fake — no real sleep, ever; bound to a
    clock it moves it by the requested seconds."""

    def __init__(self, clock: _SteppedClock | None = None) -> None:
        self.requested: list[float] = []
        self._clock = clock

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)
        if self._clock is not None:
            self._clock.advance(seconds)


class _World:
    """A green batch of walk-less members; the ruleset reads stand. The
    turn's clock started when the batch turned green (``next_since``)."""

    def __init__(
        self,
        tmp_path: Path,
        *,
        prs: tuple[int, ...] = (101, 102),
        run_ids: tuple[str | None, ...] | None = None,
        clock: Clock | None = None,
    ) -> None:
        self.upstream, self.main = make_repo_pair(tmp_path)
        self.ledger = connect(tmp_path / "ledger.db")
        migrate(self.ledger)
        self.runner = InterceptRunner()
        self.runner.standing(
            ruleset_list_argv(), api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1)))
        )
        self.runner.standing(
            ruleset_detail_argv(1),
            api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_CONTEXTS))),
        )
        self.store = EventStore(home=tmp_path / "home")
        self.home = tmp_path / "harness-home"
        clock = clock if clock is not None else _NOW
        self.sleeper = _Sleeper(clock if isinstance(clock, _SteppedClock) else None)
        self.seams = QueueSeams(
            main_checkout=self.main.resolve(),
            runner=self.runner,
            client=GhClient(
                runner=self.runner, clock=clock, sleeper=self.sleeper, store=self.store
            ),
            ledger=self.ledger,
            store=self.store,
            clock=clock,
            sleeper=self.sleeper,
            home=self.home,
            scratch_dir=tmp_path / "scratch",
            watch_script=tmp_path / "pr-watch.sh",
            proc_root=tmp_path / "proc",
        )
        entries = [
            _enqueue(
                self.ledger,
                pr=pr,
                run_id=None if run_ids is None else run_ids[index - 1],
                owner_walk=run_ids is None and pr < 200,
            )
            for index, pr in enumerate(prs, start=1)
        ]
        base = git_out("rev-parse", "origin/main", cwd=self.main)
        tree = git_out("rev-parse", "origin/main^{tree}", cwd=self.main)
        self.batch = form_batch(self.ledger, members=entries, base_sha=base, clock=_NOW)
        self.ledger.execute(
            "UPDATE queue_batch SET state = 'green', pr = ?, next_position = 1, "
            "next_since = ?, tips_json = ? WHERE batch_id = ?",
            (
                _BATCH_PR,
                clock.now().isoformat(),
                json.dumps([tree] * len(prs)),
                self.batch.batch_id,
            ),
        )
        rebuilt = get_batch(self.ledger, self.batch.batch_id)
        assert rebuilt is not None
        self.batch = rebuilt

    def _script_merge_attempt(
        self,
        pr: int,
        *,
        status_state: str = "OPEN",
        main: str = "success",
        merge_state_status: str = "CLEAN",
        with_merge: bool = True,
    ) -> None:
        """One ``pr_merge`` attempt minus the ruleset reads (they are
        standing answers): the bash status child, the draft read, the
        main-CI listing, then the merge child when it is reached."""
        self.runner.append_script(
            "bash",
            FakeResult(
                returncode=0,
                stdout=status_document(
                    pr=str(pr),
                    state=status_state,
                    head_ref_oid=_head_of(pr),
                    merge_state_status=merge_state_status,
                    checks=tuple(check_row(check_class="PASS", name=n) for n in _CONTEXTS),
                ),
            ),
        )
        self.runner.append_script(
            "gh", FakeResult(returncode=0, stdout=pr_view_object(isDraft=False))
        )
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=cli_json({"databaseId": 4100, "status": "completed", "conclusion": main}),
            ),
        )
        if with_merge:
            self.runner.append_script("gh", FakeResult(returncode=0))

    def _script_confirm_merged(self) -> None:
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=pr_view_object(state="MERGED", mergeCommit={"oid": "f" * 40}),
            ),
        )

    def _script_retire(self, *, state: str = "OPEN", close_rc: int = 0) -> None:
        """The finalize's gh children: the state read, then — for an
        OPEN PR — the comment and the close (``close_rc`` fails it)."""
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=json.dumps({"number": _BATCH_PR, "title": "queue", "state": state}).encode(),
            ),
        )
        if state == "OPEN":
            self.runner.append_script("gh", FakeResult(returncode=0))
            self.runner.append_script("gh", FakeResult(returncode=close_rc))

    def _script_evidence(self, *, exit_code: int, document: bytes) -> None:
        """The bash wait child and its follow-up status read."""
        self.runner.append_script("bash", FakeResult(returncode=exit_code, stdout=b"progress\n"))
        self.runner.append_script("bash", FakeResult(returncode=0, stdout=document))


def _enqueue(
    conn: sqlite3.Connection, *, pr: int, run_id: str | None, owner_walk: bool = False
) -> QueueEntry:
    entry, _verdict = enqueue(
        conn,
        pr=pr,
        branch=f"feat/member-{pr}",
        head_sha=_head_of(pr),
        evidence_run_id=1,
        evidence_started_at=_NOW.now(),
        run_id=run_id,
        singleton=False,
        clock=_NOW,
    )
    if owner_walk and run_id is None:
        conn.execute("UPDATE queue_entry SET run_id = ? WHERE pr = ?", (f"walk-{pr}", pr))
        refreshed = get_entry(conn, pr)
        assert refreshed is not None
        return refreshed
    return entry


_GREEN_DOCUMENT = status_document(pr="55", checks=(check_row(check_class="PASS", name="L1"),))
_CLOSED_DOCUMENT = status_document(pr="55", state="CLOSED")


# --- run_once's routing (D15) ---


def test_run_once_routes_each_batch_state(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(301, 302))
    batch_id = world.batch.batch_id
    # building whose claim another actor holds: the route reached the
    # build and its NotMine reads idle.
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'building' WHERE batch_id = ?", (batch_id,)
    )
    assert claim_build(world.ledger, batch_id, actor="other", clock=_NOW) is True
    assert isinstance(run_once(world.seams, actor="queue"), Idle)
    # testing: the evidence wait goes green — the batch advances.
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'testing', pr = 55, claimed_by = NULL WHERE batch_id = ?",
        (batch_id,),
    )
    world._script_evidence(exit_code=0, document=_GREEN_DOCUMENT)
    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Advanced)
    assert outcome.kind == "green"
    # green with a walk-held fresh turn: the member's walk lands it —
    # the run stays idle.
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'green', pr = 55, next_position = 1 WHERE batch_id = ?",
        (batch_id,),
    )
    world.ledger.execute("UPDATE queue_entry SET run_id = 'run-1' WHERE pr = 301")
    assert isinstance(run_once(world.seams, actor="queue"), Idle)
    # a landed (terminal) batch is not in flight and nothing is pending:
    # idle.
    world.ledger.execute("UPDATE queue_batch SET state = 'landed' WHERE batch_id = ?", (batch_id,))
    assert isinstance(run_once(world.seams, actor="queue"), Idle)


def test_run_once_lands_the_walk_less_turn(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201)
    world._script_confirm_merged()
    world._script_retire()
    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Landed)
    merges = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert merges == [["gh", "pr", "merge", "201", "--repo", "D4id4los/taskboard", "--rebase"]]


def test_run_once_finalizes_a_pending_batch(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'landed', note = 'finalize_pending' WHERE batch_id = ?",
        (world.batch.batch_id,),
    )
    world._script_retire(state="CLOSED")
    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Finalized)
    assert outcome.batch_id == world.batch.batch_id


# --- the loop and its exits (D16) ---


def _drained_world(tmp_path: Path) -> "_World":
    """A world whose batch is terminal and whose member belonged to a walk
    (not a walk-less waiting entry): nothing in flight, nothing pending,
    nothing for ``queue run`` to drive — the empty queue."""
    world = _World(tmp_path, prs=(201,), run_ids=("walk-201",))
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'split' WHERE batch_id = ?",
        (world.batch.batch_id,),
    )
    return world


def test_run_queue_drains_an_empty_queue(tmp_path: Path) -> None:
    world = _drained_world(tmp_path)
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 0
    assert result.document["outcome"] == "drained"
    assert result.document["polls"] == 1
    assert result.document["once"] is False
    assert result.document["batch_id"] is None
    assert result.document["pr"] is None
    assert result.document["reason"] is None
    assert world.sleeper.requested == []


def test_run_queue_once_performs_one_poll(tmp_path: Path) -> None:
    world = _drained_world(tmp_path)
    result = run_queue(world.seams, once=True, actor="queue")
    assert result.exit_code == 0
    assert result.document["once"] is True
    assert result.document["outcome"] == "drained"
    assert result.document["polls"] == 1
    # One poll of a landing world lands the turn holder — and reports
    # what the poll left: the member landed, the next is due.
    landing_dir = tmp_path / "landing"
    landing_dir.mkdir()
    landing = _World(landing_dir, prs=(201, 202))
    landing._script_merge_attempt(201)
    landing._script_confirm_merged()
    result = run_queue(landing.seams, once=True, actor="queue")
    assert result.exit_code == 0
    assert result.document["polls"] == 1
    assert result.document["batch_id"] == landing.batch.batch_id
    assert result.document["pr"] == _BATCH_PR
    row = get_batch(landing.ledger, landing.batch.batch_id)
    assert row is not None
    assert row.next_position == 2  # one poll landed one member


def test_run_queue_parks_at_the_poll_limit(tmp_path: Path) -> None:
    """120 consecutive no-change polls park the run (reason
    ``queue_wait``): every poll's tree read is could-not-check."""
    world = _World(tmp_path, prs=(201,))
    broken = tmp_path / "not-a-repo"
    broken.mkdir()
    world.seams = replace(world.seams, main_checkout=broken)
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 2
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == "queue_wait"
    assert result.document["polls"] == QUEUE_POLL_LIMIT
    assert world.sleeper.requested == [float(QUEUE_POLL_SECONDS)] * (QUEUE_POLL_LIMIT - 1)


def test_run_queue_parks_on_lag_at_its_bound(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    for _ in range(TURN_SECONDS // QUEUE_POLL_SECONDS):
        # GitHub's merge state lags behind the previous landing: the
        # typed ``MergeStateNotClean`` writes nothing and waits.
        world._script_merge_attempt(201, merge_state_status="BLOCKED", with_merge=False)
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 2
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == "merge_state_lag"
    assert result.document["polls"] == TURN_SECONDS // QUEUE_POLL_SECONDS


def test_run_queue_parks_on_main_red_at_the_limit(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    for _ in range(MAIN_RED_POLL_LIMIT):
        world._script_merge_attempt(201, main="failure", with_merge=False)
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 2
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == "main_red"
    assert result.document["polls"] == MAIN_RED_POLL_LIMIT


def test_run_queue_reports_ejected(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201, status_state="CLOSED")
    world._script_retire()
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 1
    assert result.document["outcome"] == "ejected"
    # The document names the ejected MEMBER and why — never the batch PR.
    assert result.document["pr"] == 201
    assert result.document["reason"] == "pr_closed"
    assert result.document["batch_id"] == world.batch.batch_id
    member = get_entry(world.ledger, 201)
    assert member is not None
    assert member.state is EntryState.EJECTED


def test_run_queue_reports_aborted(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'testing' WHERE batch_id = ?",
        (world.batch.batch_id,),
    )
    world._script_evidence(exit_code=0, document=_CLOSED_DOCUMENT)
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 3
    assert result.document["outcome"] == "aborted"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED


def test_run_queue_sleeps_through_the_sleeper(tmp_path: Path) -> None:
    """A lag poll, a landed poll, then the drain: every wait between
    polls rides the injected sleeper at the queue's poll interval."""
    world = _World(tmp_path, prs=(201,))
    # Poll 1: GitHub's merge state lags — no write, sleep, re-poll.
    world._script_merge_attempt(201, merge_state_status="BLOCKED", with_merge=False)
    # Poll 2: the merge attempt goes through, the last member lands and
    # the finalize closes the batch PR.
    world._script_merge_attempt(201)
    world._script_confirm_merged()
    world._script_retire()
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 0
    assert result.document["outcome"] == "drained"
    assert result.document["polls"] == 3
    assert world.sleeper.requested == [float(QUEUE_POLL_SECONDS)] * 2


# --- a batch in flight is never "drained" (D15; P3: a wait is never drained) ---


def test_run_queue_waits_for_a_walk_held_turn_then_proxy_lands_it(tmp_path: Path) -> None:
    """A walk-driven member holds the first turn: the run has nothing
    to do for ``TURN_SECONDS`` — it sleeps and re-polls, it does NOT
    exit "drained" with the batch in flight. Past the bound the turn is
    proxy-due (design D6) and the run lands it, then the walk-less
    member behind it, and only then reports drained."""
    stepped = _SteppedClock(_NOW.now())
    world = _World(tmp_path, prs=(101, 102), run_ids=("run-1", None), clock=stepped)
    for pr in (101, 102):
        world._script_merge_attempt(pr)
        world._script_confirm_merged()
    world._script_retire()
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 0
    assert result.document["outcome"] == "drained"
    # Five polls inside the turn (ages 0 … 240 s), the sixth at 300 s.
    polls_to_proxy = TURN_SECONDS // QUEUE_POLL_SECONDS + 1
    assert result.document["polls"] == polls_to_proxy + 2
    assert world.sleeper.requested == [float(QUEUE_POLL_SECONDS)] * (polls_to_proxy + 1)
    merges = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert [c[3] for c in merges] == ["101", "102"]
    for pr in (101, 102):
        member = get_entry(world.ledger, pr)
        assert member is not None
        assert member.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED


def test_run_queue_parks_when_another_actor_holds_the_batch(tmp_path: Path) -> None:
    """Another actor holds the build claim: every poll is idle with the
    batch in flight. The run waits through ``QUEUE_POLL_LIMIT`` such
    polls and parks (``queue_wait``) — it never reports the queue
    drained."""
    world = _World(tmp_path, prs=(301, 302))
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'building' WHERE batch_id = ?", (world.batch.batch_id,)
    )
    assert claim_build(world.ledger, world.batch.batch_id, actor="other", clock=_NOW) is True
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 2
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == "queue_wait"
    assert result.document["polls"] == QUEUE_POLL_LIMIT
    assert result.document["batch_id"] == world.batch.batch_id
    assert world.sleeper.requested == [float(QUEUE_POLL_SECONDS)] * (QUEUE_POLL_LIMIT - 1)


def test_run_queue_reports_a_tree_mismatch_as_aborted(tmp_path: Path) -> None:
    """The tree check failed after a confirmed landing: the sequence
    stopped and the batch aborted — the run exits 3 with the mismatch
    as the reason, never 0 ``drained`` (the acceptance: 3 when the
    batch was aborted)."""
    world = _World(tmp_path, prs=(101, 102), run_ids=(None, None))
    world.ledger.execute(
        "UPDATE queue_batch SET tips_json = ? WHERE batch_id = ?",
        (json.dumps(["0" * 40, "1" * 40]), world.batch.batch_id),
    )
    world._script_merge_attempt(101)
    world._script_confirm_merged()
    world._script_retire()
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 3
    assert result.document["outcome"] == "aborted"
    assert result.document["reason"] == "landing_tree_mismatch"
    assert result.document["batch_id"] == world.batch.batch_id
    assert result.document["polls"] == 1
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED


@pytest.mark.parametrize(
    ("script", "reason"),
    [
        ("lag", "merge_state_lag"),
        ("red", "main_red"),
        ("unreadable", "could_not_check"),
        ("walk_held", "queue_wait"),
    ],
)
def test_run_queue_once_reports_a_wait_as_parked(tmp_path: Path, script: str, reason: str) -> None:
    """``--once`` performs one poll and reports what the poll left:
    ``drained`` only when nothing is due. A poll that left a wait —
    GitHub's lag, a red main, an unreadable tree, a turn a live walk
    holds — is ``parked``, exit 2 (P3: could-not-check is never
    drained)."""
    stepped = _SteppedClock(_NOW.now())
    run_ids = ("run-1",) if script == "walk_held" else None
    world = _World(tmp_path, prs=(201,), run_ids=run_ids, clock=stepped)
    if script == "unreadable":
        broken = tmp_path / "not-a-repo"
        broken.mkdir()
        world.seams = replace(world.seams, main_checkout=broken)
    elif script == "lag":
        world._script_merge_attempt(201, merge_state_status="BLOCKED", with_merge=False)
    elif script == "red":
        world._script_merge_attempt(201, main="failure", with_merge=False)
    result = run_queue(world.seams, once=True, actor="queue")
    assert result.exit_code == 2
    assert result.document["once"] is True
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == reason
    assert result.document["polls"] == 1
    assert world.sleeper.requested == []


def test_run_queue_parks_when_a_pending_finalize_keeps_failing(tmp_path: Path) -> None:
    """A landed batch's close is could-not-check on every poll: each
    retry changes nothing, so the polls count toward ``QUEUE_POLL_LIMIT``
    and the run parks — it never loops forever on a failing close."""
    world = _World(tmp_path, prs=(201,))
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'landed', note = 'finalize_pending' WHERE batch_id = ?",
        (world.batch.batch_id,),
    )
    for _ in range(QUEUE_POLL_LIMIT):
        # The state read says OPEN, the close fails through the client's
        # whole retry window.
        world._script_retire(close_rc=1)
        for _ in range(4):
            world.runner.append_script("gh", FakeResult(returncode=1))
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 2
    assert result.document["outcome"] == "parked"
    assert result.document["reason"] == "queue_wait"
    assert result.document["polls"] == QUEUE_POLL_LIMIT
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.note == "finalize_pending"


def test_run_once_completes_a_stop_another_actor_began(tmp_path: Path) -> None:
    """Crash recovery through the poll: an ejected member sits at the
    turn of a live batch (its stopper died before the abort). One poll
    completes the stop — the run reports the ejection with the member's
    PR, the landed prefix stays, the rest wait again."""
    world = _World(tmp_path, prs=(101, 102, 103), run_ids=("walk-101", "walk-102", "walk-103"))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 101")
    world.ledger.execute(
        "UPDATE queue_batch SET next_position = 2 WHERE batch_id = ?", (world.batch.batch_id,)
    )
    world.ledger.execute(
        "UPDATE queue_entry SET state = 'ejected', eject_reason = 'head_moved', "
        "eject_detail = '{}' WHERE pr = 102"
    )
    world._script_retire()
    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Ejected)
    assert outcome.reason == "head_moved"
    assert outcome.pr == 102
    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 0
    assert result.document["outcome"] == "drained"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert states_of(world.ledger, 101, 102, 103) == {
        101: EntryState.LANDED,
        102: EntryState.EJECTED,
        103: EntryState.WAITING,
    }
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]


def states_of(conn: sqlite3.Connection, *prs: int) -> dict[int, EntryState]:
    """The entries' states by PR number."""
    states: dict[int, EntryState] = {}
    for pr in prs:
        entry = get_entry(conn, pr)
        assert entry is not None
        states[pr] = entry.state
    return states


# --- chunk-4 D15: walk-less waiting entries in run_once's idle branch ---


def _empty_world(tmp_path: Path) -> _World:
    """A world with NO batch in flight and NO entries yet."""
    world = _World.__new__(_World)
    world.upstream, world.main = make_repo_pair(tmp_path)
    world.ledger = connect(tmp_path / "ledger.db")
    migrate(world.ledger)
    world.runner = InterceptRunner()
    world.runner.standing(
        ruleset_list_argv(), api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1)))
    )
    world.runner.standing(
        ruleset_detail_argv(1),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_CONTEXTS))),
    )
    world.store = EventStore(home=tmp_path / "home")
    world.home = tmp_path / "harness-home"
    world.sleeper = _Sleeper()
    world.seams = QueueSeams(
        main_checkout=world.main.resolve(),
        runner=world.runner,
        client=GhClient(runner=world.runner, clock=_NOW, sleeper=world.sleeper, store=world.store),
        ledger=world.ledger,
        store=world.store,
        clock=_NOW,
        sleeper=world.sleeper,
        home=world.home,
        scratch_dir=tmp_path / "scratch",
        watch_script=tmp_path / "pr-watch.sh",
        proc_root=tmp_path / "proc",
    )
    return world


def _enqueue_at(
    world: _World,
    *,
    pr: int,
    evidence_started_at: datetime,
    singleton: bool = False,
) -> QueueEntry:
    entry, _ = enqueue(
        world.ledger,
        pr=pr,
        branch=f"feat/walkless-{pr}",
        head_sha=_head_of(pr),
        evidence_run_id=900 + pr,
        evidence_started_at=evidence_started_at,
        run_id=None,
        singleton=singleton,
        clock=_NOW,
    )
    return entry


def test_run_once_direct_lands_a_lone_walk_less_entry(tmp_path: Path) -> None:
    """D15: a lone walk-less waiting entry with nothing merged since its
    evidence run started lands directly through ``pr_merge`` and moves to
    ``landed`` without forming a batch."""
    world = _empty_world(tmp_path)
    _enqueue_at(world, pr=401, evidence_started_at=datetime(2027, 1, 2, 8, 50, 0, tzinfo=UTC))
    # Poll 1: snapshot read (no merges since 08:50) -> _direct_landing ->
    # re-read snapshot (still no merges) -> pr_merge (#401) -> confirm -> landed.
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))  # poll snapshot
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))  # re-read before merge
    world._script_merge_attempt(401)
    world._script_confirm_merged()
    # Poll 2 (now drained): empty merges read -> Idle -> drained.
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))

    result = run_queue(world.seams, once=False, actor="queue")
    assert result.exit_code == 0
    assert result.document["outcome"] == "drained"
    assert result.document["polls"] == 2
    merges = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert merges == [merge_argv(401)]
    assert batch_in_flight(world.ledger) is None
    assert states_of(world.ledger, 401) == {401: EntryState.LANDED}


def test_run_once_direct_redecides_when_main_moved(tmp_path: Path) -> None:
    """D15: if ``main`` moves between the poll snapshot and the immediate
    re-read before ``pr_merge``, ``_direct_landing`` does NOT merge — the
    entry stays ``waiting`` and the next poll forms a batch."""
    world = _empty_world(tmp_path)
    _enqueue_at(world, pr=402, evidence_started_at=datetime(2027, 1, 2, 8, 50, 0, tzinfo=UTC))
    moved_merge = json.dumps(
        [{"number": 10, "mergedAt": "2027-01-02T08:55:00Z", "headRefOid": "a" * 40}]
    ).encode()
    # Poll 1: snapshot sees nothing merged -> calls _direct_landing ->
    # immediate re-read sees main moved -> returns Idle (zero merge argv!).
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=moved_merge))
    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Idle)
    assert [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]] == []
    assert states_of(world.ledger, 402) == {402: EntryState.WAITING}

    # Poll 2: snapshot sees main moved -> decide_entry -> FORM_BATCH -> forms batch!
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=moved_merge))
    outcome2 = run_once(world.seams, actor="queue")
    assert isinstance(outcome2, Advanced)
    assert outcome2.kind == "formed"
    assert outcome2.batch_id == 1
    assert states_of(world.ledger, 402) == {402: EntryState.BATCHED}
    batch = batch_in_flight(world.ledger)
    assert batch is not None
    assert batch.batch_id == 1
    assert batch.state is BatchState.BUILDING


def test_run_once_forms_a_batch_for_walk_less_entries(tmp_path: Path) -> None:
    """D15: two walk-less waiting entries form a batch atomically in
    readiness order (or a single forced-batch singleton forms a batch even
    when direct was possible)."""
    world = _empty_world(tmp_path)
    t1 = datetime(2027, 1, 2, 8, 40, 0, tzinfo=UTC)
    t2 = datetime(2027, 1, 2, 8, 45, 0, tzinfo=UTC)
    _enqueue_at(world, pr=403, evidence_started_at=t1)
    _enqueue_at(world, pr=404, evidence_started_at=t2)
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))

    outcome = run_once(world.seams, actor="queue")
    assert isinstance(outcome, Advanced)
    assert outcome.kind == "formed"
    assert outcome.batch_id == 1
    batch = batch_in_flight(world.ledger)
    assert batch is not None
    assert batch.state is BatchState.BUILDING
    assert states_of(world.ledger, 403, 404) == {
        403: EntryState.BATCHED,
        404: EntryState.BATCHED,
    }
    e3 = get_entry(world.ledger, 403)
    e4 = get_entry(world.ledger, 404)
    assert e3 is not None and e3.position == 1
    assert e4 is not None and e4.position == 2

    # Also test MergeStateNotClean on direct landing leaves the entry waiting.
    lag_dir = tmp_path / "lag"
    lag_dir.mkdir(exist_ok=True)
    world2 = _empty_world(lag_dir)
    _enqueue_at(world2, pr=405, evidence_started_at=t1)
    world2.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))
    world2.runner.append_script("gh", FakeResult(returncode=0, stdout=b"[]"))
    world2._script_merge_attempt(405, merge_state_status="BLOCKED", with_merge=False)
    lag_out = run_once(world2.seams, actor="queue")
    assert isinstance(lag_out, Lag)
    assert states_of(world2.ledger, 405) == {405: EntryState.WAITING}
    assert merged_pulls_argv(100) in world2.runner.calls
