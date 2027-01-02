"""The landing step (stage-1 chunk-3 plan §5, §7, §10's
test_queue_landing.py catalogue): the admission of the turn holder, the
member merge through the unchanged ``pr_merge`` with the head recorded
at enqueue, and the outcome table. The batch PR's number never reaches
a merge argv (P1) — the module-level audit helper asserts it over every
recording. Typed assertions only; the gh children are scripted, git is
real only in the fixture pair.
"""

import json
import sqlite3
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import Any

from fixtures.clocks import AdvancingClock
from fixtures.gh_json import (
    api_ok,
    cli_json,
    failures,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
    transport_failure,
)
from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from fixtures.pr_watch_json import check_row, status_document

from harness.clock import Clock, FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.queue.decisions import WaitReason
from harness.queue.finalize import Done, finalize
from harness.queue.landing import (
    Ejected,
    Lag,
    Landed,
    Mismatch,
    Parked,
    RedWait,
    Unconfirmed,
    admit_for_landing,
    after_landing,
    finish_stop,
    land_member,
)
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import (
    enqueue,
    finalize_pending_batches,
    form_batch,
    get_batch,
    get_entry,
    members_of,
)
from harness.queue.trees import fetch_main_argv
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
    """The member's recorded head: deterministic, distinct, hex-40."""
    return format(pr, "040x")


class _Sleeper:
    """The recording sleeper fake — no real sleep, ever."""

    def __init__(self) -> None:
        self.requested: list[float] = []

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)


class _World:
    """A green batch of real fixture members; gh and bash scripted."""

    def __init__(
        self,
        tmp_path: Path,
        *,
        prs: tuple[int, ...] = (101, 102, 103),
        run_ids: tuple[str | None, ...] | None = None,
        clock: Clock | None = None,
    ) -> None:
        self.upstream, self.main = make_repo_pair(tmp_path)
        self.ledger = connect(tmp_path / "ledger.db")
        migrate(self.ledger)
        self.runner = InterceptRunner()
        self.store = EventStore(home=tmp_path / "home")
        self.sleeper = _Sleeper()
        clock = clock if clock is not None else _NOW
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
            home=tmp_path / "harness-home",
            scratch_dir=tmp_path / "scratch",
            watch_script=tmp_path / "pr-watch.sh",
            proc_root=tmp_path / "proc",
        )
        entries = [
            _enqueue(
                self.ledger,
                pr=pr,
                run_id=None if run_ids is None else run_ids[index - 1],
            )
            for index, pr in enumerate(prs, start=1)
        ]
        base = git_out("rev-parse", "origin/main", cwd=self.main)
        self.main_tree = git_out("rev-parse", "origin/main^{tree}", cwd=self.main)
        self.batch = form_batch(self.ledger, members=entries, base_sha=base, clock=_NOW)
        self.trees = (self.main_tree,) * len(prs)
        self._green(next_position=1)

    def _green(self, *, next_position: int, next_since: datetime | None = None) -> QueueBatch:
        """The batch sits green (or landing) with the recorded trees —
        the build's and the evidence wait's landed shape."""
        self.ledger.execute(
            "UPDATE queue_batch SET state = 'green', pr = ?, next_position = ?, "
            "next_since = ?, claimed_by = NULL, tips_json = ? WHERE batch_id = ?",
            (
                _BATCH_PR,
                next_position,
                next_since.isoformat() if next_since is not None else None,
                json.dumps(list(self.trees)),
                self.batch.batch_id,
            ),
        )
        rebuilt = get_batch(self.ledger, self.batch.batch_id)
        assert rebuilt is not None
        self.batch = rebuilt
        return rebuilt

    def _script_merge_attempt(
        self,
        pr: int,
        *,
        status_state: str = "OPEN",
        base_ref: str = "main",
        head: str | None = None,
        merge_state_status: str = "CLEAN",
        is_draft: bool = False,
        checks: tuple[dict[str, Any], ...] | None = None,
        ruleset_rows: int = 1,
        contexts: tuple[str, ...] = _CONTEXTS,
        main_conclusion: str = "success",
        merge_rc: int = 0,
        with_merge: bool = True,
    ) -> None:
        """One ``pr_merge`` attempt's children, in call order: the bash
        status child, the draft/labels read, the ruleset list (+detail
        when any row), the main-CI listing, then the merge child. A
        scenario a guard refuses before the merge passes
        ``with_merge=False``."""
        if checks is None:
            checks = tuple(check_row(check_class="PASS", name=name) for name in contexts)
        self.runner.append_script(
            "bash",
            FakeResult(
                returncode=0,
                stdout=status_document(
                    pr=str(pr),
                    state=status_state,
                    base_ref_name=base_ref,
                    head_ref_oid=head if head is not None else _head_of(pr),
                    merge_state_status=merge_state_status,
                    checks=checks,
                ),
            ),
        )
        self.runner.append_script(
            "gh", FakeResult(returncode=0, stdout=pr_view_object(isDraft=is_draft))
        )
        if ruleset_rows:
            self.runner.append_script(
                "gh", api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1)))
            )
            self.runner.append_script(
                "gh", api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(contexts)))
            )
        else:
            self.runner.append_script("gh", api_ok(ruleset_list_json()))
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    {"databaseId": 4100, "status": "completed", "conclusion": main_conclusion}
                ),
            ),
        )
        if with_merge:
            self.runner.append_script("gh", FakeResult(returncode=merge_rc))

    def _script_confirm_merged(self) -> None:
        """The watch-merge confirmation read: MERGED with its commit."""
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=pr_view_object(state="MERGED", mergeCommit={"oid": "f" * 40}),
            ),
        )

    def _script_retire(self, *, state: str = "OPEN", close_rc: int = 0) -> None:
        """The finalize's gh children: the PR state read, then — for an
        OPEN PR — the closing comment and the close (``close_rc`` makes
        the close child fail)."""
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=json.dumps({"number": _BATCH_PR, "title": "queue", "state": state}).encode(),
            ),
        )
        if state == "OPEN":
            self.runner.append_script("gh", FakeResult(returncode=0))
        if state == "OPEN":
            self.runner.append_script("gh", FakeResult(returncode=close_rc))


def _enqueue(conn: sqlite3.Connection, *, pr: int, run_id: str | None) -> QueueEntry:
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
    return entry


def _closing_comment(calls: list[list[str]]) -> str:
    """The text of the batch PR's closing comment — exactly one comment
    child ran, and its ``--body-file`` names the file."""
    comments = [call for call in calls if call[:3] == ["gh", "pr", "comment"]]
    assert len(comments) == 1, comments
    return Path(comments[0][comments[0].index("--body-file") + 1]).read_text(encoding="utf-8")


def _commented_members(calls: list[list[str]]) -> set[int]:
    """The member PR numbers the closing comment tabulates (its
    ``| position | pull request | head |`` rows)."""
    rows = [line for line in _closing_comment(calls).splitlines() if line.startswith("| ")]
    return {int(line.split("|")[2].strip().lstrip("#")) for line in rows[1:]}


def _assert_no_batch_merge(calls: list[list[str]]) -> None:
    """The module-level audit (P1): no recorded argv ever merges the
    batch PR — every merge argv names a member."""
    merges = [call for call in calls if call[:3] == ["gh", "pr", "merge"]]
    assert all(call[3] != str(_BATCH_PR) for call in merges), merges


def _note_actions(ledger: sqlite3.Connection) -> list[dict[str, object]]:
    """The dispatch.queue NOTEs the run wrote, oldest first."""
    rows = ledger.execute("SELECT data_json FROM event WHERE kind = 'note' ORDER BY id").fetchall()
    actions = []
    for row in rows:
        data = json.loads(str(row[0]))
        if data.get("verb") == "dispatch.queue":
            actions.append(data)
    return actions


# --- the admission and the proxy rule (D5, D12, D13) ---


def test_admit_for_landing_lands_the_turn_holder_with_the_proxy_rule(
    tmp_path: Path,
) -> None:
    # A walk-less entry (run_id NULL) has no walk to land it: proxy due
    # at once.
    world = _World(tmp_path, run_ids=(None, "run-1", "run-2"))
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "land"
    assert admission.entry is not None
    assert admission.entry.pr == 101
    assert admission.proxy is True
    # The second member holds a live walk and the turn is fresh (a NULL
    # next_since — a batch that just turned green — reads as age zero):
    # proxy False. Move the turn to it first.
    world._green(next_position=2)
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "land"
    assert admission.entry is not None
    assert admission.entry.pr == 102
    assert admission.proxy is False
    # The same member with a turn older than TURN_SECONDS: proxy due.
    world._green(next_position=2, next_since=_NOW.now() - timedelta(seconds=301))
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "land"
    assert admission.entry is not None
    assert admission.entry.pr == 102
    assert admission.proxy is True


def test_admit_for_landing_waits_when_the_batch_is_not_green(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'testing' WHERE batch_id = ?", (world.batch.batch_id,)
    )
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "wait"
    assert admission.wait is not None
    assert admission.wait.reason == "batch_not_green"


def test_main_moved_at_position_one_marks_the_batch_stale(tmp_path: Path) -> None:
    """D13: nothing landed and main moved under the batch — the batch
    rebuilds (building again, claim cleared)."""
    world = _World(tmp_path)
    moved = git_out("rev-parse", "origin/main", cwd=world.main)
    world.ledger.execute(
        "UPDATE queue_batch SET base_sha = ? WHERE batch_id = ?",
        ("0" * 40, world.batch.batch_id),
    )
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "stale"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.BUILDING
    assert row.note == "stale_main"
    assert row.claimed_by is None
    assert moved  # the real fetched position was read (no synthetic sha)


def test_main_moved_after_a_landed_prefix_stops_and_requeues(tmp_path: Path) -> None:
    """D13 at position 2: a landed prefix and a broken tree match — the
    batch aborts, the members behind the prefix return to waiting, and
    the dead batch's PR is retired (never merged): a new batch gets a
    new PR, this one must not stay open."""
    world = _World(tmp_path)
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 101")
    world._green(next_position=2, next_since=None)
    world.ledger.execute(
        "UPDATE queue_batch SET tips_json = ? WHERE batch_id = ?",
        (json.dumps(["0" * 40, "1" * 40]), world.batch.batch_id),
    )
    world._script_retire()
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "requeued"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "main_moved"
    prefix = get_entry(world.ledger, 101)
    assert prefix is not None
    assert prefix.state is EntryState.LANDED
    for pr in (102, 103):
        member = get_entry(world.ledger, pr)
        assert member is not None
        assert member.state is EntryState.WAITING
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert closes == [
        ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
    ]
    _assert_no_batch_merge(world.runner.calls)


# --- the member merge (D7) and the outcome table (§7) ---


def test_land_member_merges_the_member_with_the_head_recorded_at_enqueue(
    tmp_path: Path,
) -> None:
    world = _World(tmp_path)
    world._script_merge_attempt(101)
    world._script_confirm_merged()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Landed)
    merges = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert merges == [["gh", "pr", "merge", "101", "--repo", "D4id4los/taskboard", "--rebase"]]
    # The snapshot child named the member, not the batch PR.
    status_children = [c for c in world.runner.calls if c[0] == "bash" and "status" in c]
    assert status_children and status_children[0][3] == "101"
    _assert_no_batch_merge(world.runner.calls)
    # The landed member and the advanced turn.
    landed = get_entry(world.ledger, 101)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDING
    assert row.next_position == 2
    actions = [str(note.get("action")) for note in _note_actions(world.ledger)]
    assert actions[0] == "land"
    assert "landed" in actions


# --- the tree check, the turn, the stops (D2, D11; plan §11 step 3) ---


def test_tree_check_equal_marks_landed_and_advances_the_turn(tmp_path: Path) -> None:
    """A batch of one lands through the same protocol: position 1 is
    admitted against the base SHA, and the post-landing check compares
    TREES read from the fetched refs."""
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201)
    world._script_confirm_merged()
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Landed)
    fetches = [c for c in world.runner.calls if c[:2] == ["git", "-C"] and "fetch" in c]
    assert fetches == [
        [
            "git",
            "-C",
            str(world.main.resolve()),
            "fetch",
            "--quiet",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        ]
    ]
    landed = get_entry(world.ledger, 201)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    # The last member's turn claim ran the finalize: the batch ends
    # landed, its PR closed, the branch deleted.
    assert row.state is BatchState.LANDED
    assert row.note is None
    assert row.next_position == 2
    assert git_out("branch", "--list", "queue/1", cwd=world.main) == ""
    _assert_no_batch_merge(world.runner.calls)


def test_tree_check_mismatch_marks_the_member_landed_and_stops_the_sequence(
    tmp_path: Path,
) -> None:
    """D11: the member's PR did merge but ``main``'s tree differs from
    the tree the batch tested — the member counts as landed (its walk's
    finish flow must run), the sequence stops, the members behind it
    return to waiting, and the batch PR is retired."""
    world = _World(tmp_path, prs=(101, 102))
    # The recorded tree is stale — main moved under the landing.
    world.ledger.execute(
        "UPDATE queue_batch SET tips_json = ? WHERE batch_id = ?",
        (json.dumps(["0" * 40]), world.batch.batch_id),
    )
    refreshed = get_batch(world.ledger, world.batch.batch_id)
    assert refreshed is not None
    world.batch = refreshed
    world._script_merge_attempt(101)
    world._script_confirm_merged()
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Mismatch)
    landed = get_entry(world.ledger, 101)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "landing_tree_mismatch"
    behind = get_entry(world.ledger, 102)
    assert behind is not None
    assert behind.state is EntryState.WAITING
    actions = [str(note.get("action")) for note in _note_actions(world.ledger)]
    assert "tree_mismatch" in actions
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert len(closes) == 1
    _assert_no_batch_merge(world.runner.calls)
    # The sequence stopped: the member behind it is never admitted from
    # this batch again.
    again = admit_for_landing(world.seams, world.batch.batch_id)
    assert again.kind == "wait"
    assert again.wait is not None
    assert again.wait.reason is WaitReason.BATCH_NOT_GREEN


def test_trees_unreadable_parks_without_a_write(tmp_path: Path) -> None:
    """P3: a failed fetch is could-not-check — never equal. The landing
    parks with the ledger untouched; the next actor completes it through
    the racing-actor path."""
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201)
    world._script_confirm_merged()
    world.runner.standing(
        fetch_main_argv(world.main.resolve()),
        FakeResult(returncode=128, stdout=b"", stderr=b"fetch boom"),
    )
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Parked)
    member = get_entry(world.ledger, 201)
    assert member is not None
    assert member.state is EntryState.BATCHED  # no write
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN  # no write
    assert row.next_position == 1


def test_racing_actor_pr_not_open_merged_records_landed_with_one_merge_argv(
    tmp_path: Path,
) -> None:
    """A second actor meeting ``PrNotOpen(MERGED)`` verifies and records
    — it never issues its own merge argv."""
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201, status_state="MERGED", with_merge=False)
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Landed)
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    landed = get_entry(world.ledger, 201)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.next_position == 2


# --- idempotency and crash recovery (D12; design §9) ---


def test_step_twice_is_a_no_op(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world._script_merge_attempt(101)
    world._script_confirm_merged()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    first = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(first, Landed)
    # The second admission names the NEXT member, never the landed one.
    second = admit_for_landing(world.seams, world.batch.batch_id)
    assert second.kind == "land"
    assert second.entry is not None
    assert second.entry.pr == 102


def test_crash_after_the_merge_is_completed_by_the_next_actor(tmp_path: Path) -> None:
    """An actor died after the merge landed but before any ledger write:
    the next actor's landing meets ``PrNotOpen(MERGED)`` and completes
    the step."""
    world = _World(tmp_path, prs=(201,))
    world._script_merge_attempt(201, status_state="MERGED", with_merge=False)
    world._script_retire()
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "land"
    assert admission.entry is not None
    outcome = land_member(world.seams, world.batch, admission.entry, proxy=admission.proxy)
    assert isinstance(outcome, Landed)
    landed = get_entry(world.ledger, 201)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.next_position == 2


def test_crash_after_mark_landed_is_completed_by_the_next_actor(tmp_path: Path) -> None:
    """An actor died between ``mark_landed`` and ``advance_turn``: the
    admission returns ``already_landed`` and ``after_landing`` — called
    directly, never a second merge — completes the turn."""
    world = _World(tmp_path, prs=(201,))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 201")
    world._script_retire()
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "already_landed"
    assert admission.entry is not None
    outcome = after_landing(world.seams, world.batch, admission.entry)
    assert isinstance(outcome, Landed)
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.next_position == 2


def test_crash_after_the_turn_advanced_is_completed_by_the_next_actor(
    tmp_path: Path,
) -> None:
    """Every member landed and the turn moved past the last position:
    the admission says finalize is due (D12's third shape)."""
    world = _World(tmp_path, prs=(201,))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 201")
    world._green(next_position=2)
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "finalize_due"


def test_crash_after_the_ejection_is_completed_by_the_next_actor(tmp_path: Path) -> None:
    """An actor died between ``eject_entry`` and the stop's abort: the
    ejected member still sits at the turn of a live batch. The next
    actor's admission says the stop is due and completes it — the landed
    prefix stays, the members behind return to waiting, the batch PR is
    retired once — and nothing is ejected a second time."""
    world = _World(tmp_path, prs=(101, 102, 103))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 101")
    world._green(next_position=2)
    world.ledger.execute(
        "UPDATE queue_entry SET state = 'ejected', eject_reason = 'head_moved', "
        "eject_detail = '{}' WHERE pr = 102"
    )
    world._script_retire()
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "stop_due"
    assert admission.entry is not None
    assert admission.entry.pr == 102
    outcome = finish_stop(world.seams, world.batch, admission.entry)
    assert isinstance(outcome, Ejected)
    assert outcome.reason == "head_moved"
    assert outcome.pr == 102
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "ejected:102"
    states = {}
    for pr in (101, 102, 103):
        member = get_entry(world.ledger, pr)
        assert member is not None
        states[pr] = member.state
    assert states == {101: EntryState.LANDED, 102: EntryState.EJECTED, 103: EntryState.WAITING}
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert closes == [
        ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
    ]
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]


def test_last_member_landed_finalizes(tmp_path: Path) -> None:
    """The k-of-k landing: the last member's turn claim runs the
    finalize — the batch PR is closed (never merged) exactly once, the
    branch is deleted, and the batch ends landed."""
    world = _World(tmp_path, prs=(101, 102))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 101")
    world._green(next_position=2)
    world._script_merge_attempt(102)
    world._script_confirm_merged()
    world._script_retire()
    git("branch", "queue/1", cwd=world.main)
    admission = admit_for_landing(world.seams, world.batch.batch_id)
    assert admission.kind == "land"
    assert admission.entry is not None
    outcome = land_member(world.seams, world.batch, admission.entry, proxy=admission.proxy)
    assert isinstance(outcome, Landed)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED
    assert row.note is None
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert closes == [
        ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
    ]
    # The member's own merge ran; the batch PR's number never did.
    _assert_no_batch_merge(world.runner.calls)
    assert git_out("branch", "--list", "queue/1", cwd=world.main) == ""
    landed = get_entry(world.ledger, 102)
    assert landed is not None
    assert landed.state is EntryState.LANDED


def test_landing_refusals_eject_the_member_and_stop(tmp_path: Path) -> None:
    """§7's stop rows, parametrized: the member ejects with the guard's
    name as evidence and the sequence stops after it — the members
    behind it return to waiting, the batch PR is retired."""
    cases: list[tuple[str, dict[str, object]]] = [
        ("pr_closed", {"status_state": "CLOSED"}),
        ("head_moved", {"head": "b" * 40}),
        ("Draft", {"is_draft": True}),
        ("BaseNotMain", {"base_ref": "other"}),
        ("RequiredChecksUnknown", {"ruleset_rows": 0}),
        ("ChecksPending", {"checks": ()}),
        (
            "ChecksFailing",
            {"checks": (check_row(check_class="FAIL", name="Test Execution"),)},
        ),
    ]
    for reason, kwargs in cases:
        case_dir = tmp_path / reason.replace("_", "-")
        case_dir.mkdir()
        world = _World(case_dir)
        world._script_merge_attempt(101, with_merge=False, **kwargs)  # type: ignore[arg-type]
        world._script_retire()
        entry = members_of(world.ledger, world.batch.batch_id)[0]
        assert entry.position is not None
        outcome = land_member(world.seams, world.batch, entry, proxy=False)
        assert isinstance(outcome, Ejected), reason
        assert outcome.reason == reason, reason
        ejected = get_entry(world.ledger, 101)
        assert ejected is not None
        assert ejected.state is EntryState.EJECTED, reason
        assert ejected.eject_reason == reason, reason
        row = get_batch(world.ledger, world.batch.batch_id)
        assert row is not None
        assert row.state is BatchState.ABORTED, reason
        assert row.note == f"ejected:{entry.pr}", reason
        for pr in (102, 103):
            member = get_entry(world.ledger, pr)
            assert member is not None
            assert member.state is EntryState.WAITING, reason
        closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
        assert closes == [
            ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
        ], reason
        _assert_no_batch_merge(world.runner.calls)
        # The sequence stopped: a later member is never admitted from
        # this batch again.
        again = admit_for_landing(world.seams, world.batch.batch_id)
        assert again.kind == "wait", reason
        assert again.wait is not None, reason
        assert again.wait.reason is WaitReason.BATCH_NOT_GREEN, reason


def test_stop_close_failure_marks_the_batch_pending_for_retry(tmp_path: Path) -> None:
    """The stop ran, but the batch PR's close is could-not-check: the
    aborted batch carries ``finalize_pending`` instead of leaking an
    open PR no verb can close (``queue abort`` refuses a terminal batch)
    — D9's readers list it, the abort reason survives in the NOTE, and
    the retry closes it and keeps the state."""
    world = _World(tmp_path)
    world._script_merge_attempt(101, status_state="CLOSED", with_merge=False)
    world._script_retire(close_rc=1)
    # The close child fails through the client's whole retry window.
    for _ in range(4):
        world.runner.append_script("gh", FakeResult(returncode=1))
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Ejected)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "finalize_pending"
    assert [b.batch_id for b in finalize_pending_batches(world.ledger)] == [world.batch.batch_id]
    pending = [
        note for note in _note_actions(world.ledger) if note.get("action") == "finalize_pending"
    ]
    assert len(pending) == 1
    assert pending[0].get("lost_note") == "ejected:101"
    # The next poll's retry: the PR is still open — comment, close, the
    # note clears, the aborted state is kept.
    world._script_retire()
    assert isinstance(finalize(world.seams, row), Done)
    assert finalize_pending_batches(world.ledger) == []
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note is None
    _assert_no_batch_merge(world.runner.calls)


def test_stopped_batch_comment_names_the_members_returned_to_waiting(tmp_path: Path) -> None:
    """The closing comment on a stopped batch's PR tabulates every
    member as tested — including the ones the stop just returned to
    waiting, which have left the batch before the comment renders."""
    world = _World(tmp_path, prs=(101, 102, 103))
    world._script_merge_attempt(101, status_state="CLOSED", with_merge=False)
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    assert isinstance(land_member(world.seams, world.batch, entry, proxy=False), Ejected)
    assert _commented_members(world.runner.calls) == {101, 102, 103}
    assert "ejected:101" in _closing_comment(world.runner.calls)


def test_landing_ejection_behind_a_landed_prefix_keeps_the_prefix(tmp_path: Path) -> None:
    """A landing-phase ejection at position 2 of 3: the landed prefix
    stays landed, only the members behind the ejected one return to
    waiting, and the batch PR is retired once (plan §12's 2-of-3
    fixture)."""
    world = _World(tmp_path, prs=(101, 102, 103))
    world.ledger.execute("UPDATE queue_entry SET state = 'landed' WHERE pr = 101")
    world._green(next_position=2)
    world._script_merge_attempt(102, head="b" * 40, with_merge=False)
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[1]
    assert entry.pr == 102
    assert entry.position == 2
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Ejected)
    assert outcome.reason == "head_moved"
    assert outcome.pr == 102
    states = {}
    for pr in (101, 102, 103):
        member = get_entry(world.ledger, pr)
        assert member is not None
        states[pr] = member.state
    assert states == {101: EntryState.LANDED, 102: EntryState.EJECTED, 103: EntryState.WAITING}
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "ejected:102"
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert len(closes) == 1
    _assert_no_batch_merge(world.runner.calls)


def test_merge_refused_ejects_the_member_and_stops(tmp_path: Path) -> None:
    """The merge child failed and the read-back says OPEN with the
    guards still green: the re-issued merge fails too — the typed
    ``MergeRefused`` ejects the member (GitHub refused, PR still open)."""
    world = _World(tmp_path)
    world._script_merge_attempt(101, merge_rc=7)
    # The read-back after the settle interval: the PR is still OPEN.
    world.runner.append_script("gh", FakeResult(returncode=0, stdout=pr_view_object(state="OPEN")))
    # The re-evaluation's fresh guarded snapshot, then the failed
    # re-issue.
    world._script_merge_attempt(101, merge_rc=7)
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Ejected)
    assert outcome.reason == "merge_refused"
    merges = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert len(merges) == 2
    _assert_no_batch_merge(world.runner.calls)
    ejected = get_entry(world.ledger, 101)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    # The evidence is the guard's structured payload, like every row.
    assert ejected.eject_detail is not None
    assert json.loads(ejected.eject_detail) == {"returncode": 7}
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED


def test_merge_watch_seeing_the_pr_closed_ejects_the_member_and_stops(
    tmp_path: Path,
) -> None:
    """The merge child ran, but the confirmation watch reads the member
    PR CLOSED: ``pr_merge`` RETURNS ``merged=False`` (nothing is raised)
    and the member never landed. It is the ``pr_closed`` row read late —
    ejected, the sequence stopped — never recorded landed, never a tree
    mismatch."""
    world = _World(tmp_path)
    world._script_merge_attempt(101)
    world.runner.append_script(
        "gh", FakeResult(returncode=0, stdout=pr_view_object(state="CLOSED"))
    )
    world._script_retire()
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Ejected)
    assert outcome.reason == "pr_closed"
    ejected = get_entry(world.ledger, 101)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    assert ejected.eject_detail == "CLOSED"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    actions = [str(note.get("action")) for note in _note_actions(world.ledger)]
    assert "landed" not in actions
    assert "tree_mismatch" not in actions
    _assert_no_batch_merge(world.runner.calls)


def test_merge_state_lag_writes_nothing(tmp_path: Path) -> None:
    """GitHub's mergeStateStatus lags behind the previous landing (D14):
    no ledger write, no merge child — the runner re-polls."""
    world = _World(tmp_path)
    world._script_merge_attempt(101, merge_state_status="BLOCKED")
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Lag)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    assert row.next_position == 1
    member = get_entry(world.ledger, 101)
    assert member is not None
    assert member.state is EntryState.BATCHED
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    actions = [str(note.get("action")) for note in _note_actions(world.ledger)]
    assert "lag" in actions


def test_main_red_writes_nothing(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world._script_merge_attempt(101, main_conclusion="failure")
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, RedWait)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    member = get_entry(world.ledger, 101)
    assert member is not None
    assert member.state is EntryState.BATCHED
    actions = [str(note.get("action")) for note in _note_actions(world.ledger)]
    assert "main_red" in actions


def test_transport_parks_without_a_write(tmp_path: Path) -> None:
    world = _World(tmp_path)
    # The snapshot child reads, then the draft read is could-not-check
    # through the client's whole bounded-retry window.
    world.runner.append_script(
        "bash",
        FakeResult(
            returncode=0,
            stdout=status_document(
                pr="101",
                state="OPEN",
                head_ref_oid=_head_of(101),
                checks=tuple(check_row(check_class="PASS", name=name) for name in _CONTEXTS),
            ),
        ),
    )
    for result in failures(5, transport_failure):
        world.runner.append_script("gh", result)
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Parked)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    member = get_entry(world.ledger, 101)
    assert member is not None
    assert member.state is EntryState.BATCHED
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]


def test_watch_timed_out_parks(tmp_path: Path) -> None:
    """The merge was accepted but the confirmation window elapsed: the
    typed ``WatchTimedOut`` parks the landing — no ledger write."""
    clock = AdvancingClock(_NOW.now(), step=timedelta(seconds=61))
    world = _World(tmp_path, clock=clock)
    world._script_merge_attempt(101)
    for _ in range(12):
        world.runner.append_script(
            "gh", FakeResult(returncode=0, stdout=pr_view_object(state="OPEN"))
        )
    entry = members_of(world.ledger, world.batch.batch_id)[0]
    assert entry.position is not None
    outcome = land_member(world.seams, world.batch, entry, proxy=False)
    assert isinstance(outcome, Unconfirmed)
    assert world.sleeper.requested  # the watch waited through the sleeper
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    member = get_entry(world.ledger, 101)
    assert member is not None
    assert member.state is EntryState.BATCHED
