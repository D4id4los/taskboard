"""The batch build (stage-1 chunk-2 plan §5, §10's test_queue_build.py
catalogue): real git in the fixture repository pair, ``gh`` scripted
through the intercept, the ledger on a throwaway file.

Every test pins typed outcomes and structure — argv lists, ledger rows,
git facts — never message text; the intercept's loud refusal proves no
``gh`` child runs where none may.
"""

from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.gh_json import cli_json
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner

from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.gh.client import GhClient, Transport
from harness.logstore import EventStore
from harness.pr.open import pr_list_head_argv
from harness.queue.body import render_batch_body
from harness.queue.build import build_batch
from harness.queue.outcomes import Aborted, AbortReason, Built, NotMine
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import (
    claim_build,
    enqueue,
    form_batch,
    get_batch,
    get_entry,
    members_of,
)
from harness.runner import FakeResult
from harness.worktrees.leases import lease_path

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))
_URL = "https://github.com/D4id4los/taskboard/pull/55"


class _World:
    """The fixture world: repository pair, migrated ledger, intercept
    runner, the queue seams — constructed once per test."""

    def __init__(self, tmp_path: Path) -> None:
        self.upstream, self.main = make_repo_pair(tmp_path)
        self.ledger = connect(tmp_path / "ledger.db")
        migrate(self.ledger)
        self.runner = InterceptRunner()
        events_home = tmp_path / "home"
        self.events_home = events_home
        client = GhClient(
            runner=self.runner, clock=_NOW, sleeper=_NoSleep(), store=EventStore(home=events_home)
        )
        self.seams = QueueSeams(
            main_checkout=self.main.resolve(),
            runner=self.runner,
            client=client,
            ledger=self.ledger,
            store=EventStore(home=events_home),
            clock=_NOW,
            sleeper=_NoSleep(),
            home=tmp_path / "harness-home",
            scratch_dir=tmp_path / "scratch",
            watch_script=tmp_path / "pr-watch.sh",
            proc_root=tmp_path / "proc",
            target_env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
        )

    def member(self, name: str, pr: int, files: dict[str, str]) -> str:
        slug = name.replace("/", "-")
        worktree = add_worktree(self.main, name, f"wt-{slug}")
        sha = commit(worktree, f"{name} (#2506)", files)
        git("push", "-q", "-u", "origin", name, cwd=worktree)
        git("update-ref", f"refs/pull/{pr}/head", sha, cwd=self.upstream)
        return sha

    def enqueue(self, pr: int, branch: str, head_sha: str) -> QueueEntry:
        entry, _verdict = enqueue(
            self.ledger,
            pr=pr,
            branch=branch,
            head_sha=head_sha,
            evidence_run_id=1,
            evidence_started_at=_NOW.now(),
            run_id=None,
            singleton=False,
            clock=_NOW,
        )
        return entry

    def batch(self, entries: list[QueueEntry], base: str | None = None) -> QueueBatch:
        if base is None:
            base = git_out("rev-parse", "origin/main", cwd=self.main)
        return form_batch(self.ledger, members=list(entries), base_sha=base, clock=_NOW)

    def move_pr_head(self, pr: int, base_sha: str, name: str, branch: str) -> str:
        """A new commit pushed onto the member's branch; the upstream's
        pull ref moves to it — the PR head moved after enqueue (D3's
        drift, the shape GitHub produces when the branch moves)."""
        tmp_wt = self.main.parent / f"wt-move-{pr}"
        git("worktree", "add", "--detach", str(tmp_wt), base_sha, cwd=self.main)
        moved = commit(tmp_wt, f"{name} moved (#2506)", {f"moved-{pr}.txt": "1\n"})
        git("push", "-q", "origin", f"HEAD:refs/heads/{branch}", cwd=tmp_wt)
        git("update-ref", f"refs/pull/{pr}/head", moved, cwd=self.upstream)
        git("worktree", "remove", str(tmp_wt), cwd=self.main)
        return moved

    def script_first_pr(self, number: int = 55) -> None:
        """Script ``pr open``'s three gh children: the empty detection
        read, the create, the read-back naming the created PR."""
        self.runner.script(
            "gh",
            [
                FakeResult(returncode=0, stdout=cli_json()),
                FakeResult(returncode=0),
                FakeResult(returncode=0, stdout=cli_json({"number": number, "url": _URL})),
            ],
        )


class _NoSleep:
    """The build's push never sleeps in these fixtures: a requested
    sleep is a test failure, not a wait."""

    def sleep(self, seconds: float) -> None:  # pragma: no cover - the loud path
        raise AssertionError(f"the build slept {seconds}s")


def _lane_path(world: _World, batch_id: int) -> Path:
    return world.main.parent / f"taskboard-WT-queue-{batch_id}"


def _worktree_paths(world: _World) -> list[str]:
    listing = git_out("worktree", "list", "--porcelain", cwd=world.main)
    return [
        line.removeprefix("worktree ").strip()
        for line in listing.splitlines()
        if line.startswith("worktree ")
    ]


def test_build_picks_in_landing_order_and_records_every_tip(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    two = world.member("feat/two", 102, {"two.txt": "2\n"})
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/two", two)]
    batch = world.batch(entries)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    assert outcome.pr == 55
    assert outcome.base == git_out("rev-parse", "origin/main", cwd=world.main)
    # The picks are the landing order: two commits on the queue branch,
    # one.txt first; each recorded tip is that position's TREE (D17).
    order = git_out("rev-list", "--reverse", f"origin/main..{outcome.head}", cwd=world.main)
    commits = order.splitlines()
    assert len(commits) == 2
    assert git_out("show", "--name-only", "--format=", commits[0], cwd=world.main) == "one.txt"
    assert git_out("show", "--name-only", "--format=", commits[1], cwd=world.main) == "two.txt"
    assert outcome.tips == tuple(
        git_out("rev-parse", f"{sha}^{{tree}}", cwd=world.main) for sha in commits
    )
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING
    assert row.pr == 55
    assert row.head_sha == outcome.head
    assert row.tips == outcome.tips
    assert row.base_sha == outcome.base
    assert [entry.pr for entry in members_of(world.ledger, batch.batch_id)] == [101, 102]


def test_build_ejects_a_conflicting_member_and_continues(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"shared.txt": "one\n"})
    two = world.member("feat/two", 102, {"shared.txt": "two\n"})
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/two", two)]
    batch = world.batch(entries)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    # The survivor built; the conflicting member was ejected with its
    # reason recorded and the branch carries only the survivor's pick.
    assert isinstance(outcome, Built)
    assert len(outcome.tips) == 1
    ejected = get_entry(world.ledger, 102)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    assert ejected.eject_reason == "conflict"
    assert ejected.batch_id is None  # it left the batch (the NOTE keeps the link)
    assert git_out("show", "--name-only", "--format=", outcome.head, cwd=world.main) == "shared.txt"
    assert [entry.pr for entry in members_of(world.ledger, batch.batch_id)] == [101]
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING


def test_build_drops_a_drifted_member_before_any_pick(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    two = world.member("feat/two", 102, {"two.txt": "2\n"})
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/two", two)]
    batch = world.batch(entries)
    # The member's PR head moved after enqueue: the pull ref points at
    # a new commit on top of the recorded head.
    world.move_pr_head(102, two, "feat/two", "feat/two")
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    dropped = get_entry(world.ledger, 102)
    assert dropped is not None
    assert dropped.state is EntryState.DROPPED
    assert dropped.eject_detail == "head_moved_at_build"
    assert dropped.batch_id is None  # it left the batch (the NOTE keeps the link)
    # The drop happened before any pick: the branch carries only the
    # survivor's commit — never the moved member's commits.
    assert git_out("show", "--name-only", "--format=", outcome.head, cwd=world.main) == "one.txt"
    survivors = get_entry(world.ledger, 101)
    assert survivors is not None
    assert survivors.state is EntryState.BATCHED


def test_build_drops_a_member_already_on_main_before_any_pick(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    two = world.member("feat/two", 102, {"two.txt": "2\n"})
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/two", two)]
    batch = world.batch(entries)
    # PR 101 merged outside the queue while it sat in the batch: its
    # recorded head is unchanged but main now contains it — the pick
    # range is empty (a git error, never a conflict).
    git("push", "-q", "origin", f"{one}:refs/heads/main", cwd=world.main)
    git("fetch", "-q", "origin", cwd=world.main)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    dropped = get_entry(world.ledger, 101)
    assert dropped is not None
    assert dropped.state is EntryState.DROPPED
    assert dropped.eject_detail == "head_on_main"
    assert dropped.batch_id is None
    # The branch carries the other member's commit only; the survivor
    # holds position 1 — positions follow the picked order, so the
    # turn never waits on a departed member and position indexes tips.
    assert git_out("show", "--name-only", "--format=", outcome.head, cwd=world.main) == "two.txt"
    assert [entry.position for entry in members_of(world.ledger, batch.batch_id)] == [1]
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert len(row.tips) == 1


def test_build_ejects_a_non_linear_member(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    worktree = add_worktree(world.main, "feat/mergey", "wt-mergey")
    commit(worktree, "m1 (#2506)", {"a.txt": "1\n"})
    git("checkout", "-q", "-b", "side", "origin/main", cwd=worktree)
    commit(worktree, "s1 (#2506)", {"b.txt": "1\n"})
    git("checkout", "-q", "feat/mergey", cwd=worktree)
    git("merge", "-q", "--no-ff", "-m", "merge side (#2506)", "side", cwd=worktree)
    mergey = git_out("rev-parse", "HEAD", cwd=worktree)
    git("push", "-q", "-u", "origin", "feat/mergey", cwd=worktree)
    git("update-ref", "refs/pull/102/head", mergey, cwd=world.upstream)
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/mergey", mergey)]
    batch = world.batch(entries)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    ejected = get_entry(world.ledger, 102)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    assert ejected.eject_reason == "non_linear"
    assert ejected.batch_id is None
    assert len(outcome.tips) == 1
    # Nothing of the member was replayed before the refusal: the branch
    # carries the survivor's commit only — neither of the merge
    # commit's files.
    assert git_out("show", "--name-only", "--format=", outcome.head, cwd=world.main) == "one.txt"
    assert git_out("rev-list", "--count", f"origin/main..{outcome.head}", cwd=world.main) == "1"


def test_build_aborts_when_no_member_remains(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    two = world.member("feat/two", 102, {"two.txt": "2\n"})
    entries = [world.enqueue(101, "feat/one", one), world.enqueue(102, "feat/two", two)]
    batch = world.batch(entries)
    # Both PR heads move: no member remains after the drops (D18).
    world.move_pr_head(101, one, "feat/one", "feat/one")
    world.move_pr_head(102, two, "feat/two", "feat/two")
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Aborted)
    assert outcome.reason is AbortReason.NO_MEMBERS
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "no_members"
    # No gh child ran: nothing is scripted and none was called.
    assert "gh" not in [call[0] for call in world.runner.calls]
    # The lane was torn down and the lease released (§5 step 5).
    assert _lane_path(world, batch.batch_id).resolve() not in [
        Path(p) for p in _worktree_paths(world)
    ]


def test_build_loser_does_nothing(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    # Another actor holds the build claim: the loser's claim matches
    # no row and nothing is created (D15).
    assert claim_build(world.ledger, batch.batch_id, actor="other", clock=_NOW) is True
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, NotMine)
    assert _lane_path(world, batch.batch_id).resolve() not in [
        Path(p) for p in _worktree_paths(world)
    ]
    assert "gh" not in [call[0] for call in world.runner.calls]


def _pushes(world: _World, since: int) -> list[list[str]]:
    return [call for call in world.runner.calls[since:] if call[:1] == ["git"] and "push" in call]


def _gh_children(world: _World, since: int) -> list[list[str]]:
    return [call for call in world.runner.calls[since:] if call[0] == "gh"]


def _move_main(world: _World) -> str:
    """``main`` moves under the batch — the stale-batch shape a rebuild
    (and every crash-window retry below) is read on."""
    moved = commit(world.main, "main moved (#2506)", {"main.txt": "1\n"})
    git("push", "-q", "origin", "main", cwd=world.main)
    return moved


def test_build_failure_releases_the_claim_so_the_next_actor_retries(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    # The open step fails transport-wise once the lane and the pick
    # exist: the detection read is wire drift (an object, not rows).
    world.runner.script("gh", [FakeResult(returncode=0, stdout=b"{}")])
    with pytest.raises(Transport):
        build_batch(world.seams, batch)
    # The row is resumable (design §7): still building, the claim back.
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.BUILDING
    assert row.claimed_by is None
    # The lane is gone and its lease released; the local branch outlives
    # it — the retry's resume shape (the branch is the batch's own).
    assert _lane_path(world, batch.batch_id).resolve() not in [
        Path(p) for p in _worktree_paths(world)
    ]
    assert not lease_path(world.seams.home, "queue-1").exists()
    assert git_out("rev-parse", "--verify", "--quiet", "refs/heads/queue/1", cwd=world.main) != ""
    # The next actor's poll claims the free row and completes the step.
    world.script_first_pr()
    retried = build_batch(world.seams, row)
    assert isinstance(retried, Built)
    assert retried.pr == 55
    assert git_out("rev-parse", "refs/heads/queue/1", cwd=world.upstream) == retried.head


def test_build_after_a_crash_before_the_ledger_write_republishes_the_lane(
    tmp_path: Path,
) -> None:
    # The previous attempt pushed the lane, opened the PR and died
    # before the ledger write: the remote carries a stale queue/1 under
    # an open PR, the row records no PR. The retry must still publish
    # the rebuilt lane — pr_open returns the existing PR without
    # pushing, so the push is the retry's own.
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    world.script_first_pr()
    assert isinstance(build_batch(world.seams, batch), Built)
    moved = _move_main(world)
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'building', pr = NULL, claimed_by = NULL "
        "WHERE batch_id = ?",
        (batch.batch_id,),
    )
    stale = get_batch(world.ledger, batch.batch_id)
    assert stale is not None
    world.runner.script(
        "gh", [FakeResult(returncode=0, stdout=cli_json({"number": 55, "url": _URL}))]
    )
    before = len(world.runner.calls)
    outcome = build_batch(world.seams, stale)
    assert isinstance(outcome, Built)
    assert outcome.pr == 55  # discovered from the remote, never re-created
    assert outcome.base == moved
    assert _pushes(world, before) == [
        [
            "git",
            "-C",
            str(_lane_path(world, batch.batch_id).resolve()),
            "push",
            "--force-with-lease",
            "origin",
            "queue/1",
        ]
    ]
    assert _gh_children(world, before) == [pr_list_head_argv("queue/1")]
    assert git_out("rev-parse", "refs/heads/queue/1", cwd=world.upstream) == outcome.head
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING
    assert row.pr == 55


def test_build_leases_the_push_when_the_remote_branch_has_no_pr(tmp_path: Path) -> None:
    # The previous attempt pushed the lane and died before the PR was
    # created: the remote carries a stale queue/1 under no PR. A plain
    # push would be refused non-fast-forward for good; the retry leases
    # its push and creates the PR once.
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    world.script_first_pr()
    assert isinstance(build_batch(world.seams, batch), Built)
    _move_main(world)
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'building', pr = NULL, claimed_by = NULL "
        "WHERE batch_id = ?",
        (batch.batch_id,),
    )
    stale = get_batch(world.ledger, batch.batch_id)
    assert stale is not None
    world.script_first_pr(number=56)
    before = len(world.runner.calls)
    outcome = build_batch(world.seams, stale)
    assert isinstance(outcome, Built)
    assert outcome.pr == 56
    (push,) = _pushes(world, before)
    assert push[4:] == ["--force-with-lease", "-u", "origin", "queue/1"]
    creates = [call for call in _gh_children(world, before) if "create" in call]
    assert len(creates) == 1
    assert git_out("rev-parse", "refs/heads/queue/1", cwd=world.upstream) == outcome.head


def test_build_pushes_only_the_queue_branch_and_opens_the_pr(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    world.script_first_pr()
    before = len(world.runner.calls)
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    # The push argv names the queue branch and nothing else; the create
    # rides --body-file; no forbidden flag appears as an element of any
    # queue child (the guarded teardown's `worktree remove --force` is
    # AGENTS §8's mandatory removal spelling — the lifecycle's, not a
    # queue-composed argv).
    queue_calls = world.runner.calls[before:]
    removals = [c for c in queue_calls if "worktree" in c and "remove" in c]
    assert len(removals) == 1
    queue_children = [c for c in queue_calls if c not in removals]
    pushes = [call for call in queue_children if call[:1] == ["git"] and "push" in call]
    assert len(pushes) == 1
    assert pushes[0][-2:] == ["origin", "queue/1"]
    creates = [call for call in queue_children if "create" in call]
    assert len(creates) == 1
    assert "--body-file" in creates[0]
    body_path = Path(str(creates[0][creates[0].index("--body-file") + 1]))
    assert body_path.exists()
    forbidden = {"--no-verify", "--force", "--admin", "--auto"}
    elements = {element for call in queue_children for element in call}
    assert not forbidden & elements
    # The upstream carries the pushed tip at the recorded head.
    assert git_out("rev-parse", "refs/heads/queue/1", cwd=world.upstream) == outcome.head


def test_build_rebuild_pushes_with_force_with_lease(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    world.script_first_pr()
    first = build_batch(world.seams, batch)
    assert isinstance(first, Built)
    # main moved; the batch row went back to building with its PR
    # recorded — the pre-rebuild state the stale-batch actor produces
    # (its reset releases the claim: the row's claim is NULL again).
    moved = commit(world.main, "main moved (#2506)", {"main.txt": "1\n"})
    git("push", "-q", "origin", "main", cwd=world.main)
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'building', claimed_by = NULL WHERE batch_id = ?",
        (batch.batch_id,),
    )
    stale = get_batch(world.ledger, batch.batch_id)
    assert stale is not None
    # pr_open detects first: one read names the head, finds the open
    # batch PR and returns it without pushing.
    world.runner.script(
        "gh", [FakeResult(returncode=0, stdout=cli_json({"number": 55, "url": _URL}))]
    )
    before = len(world.runner.calls)
    second = build_batch(world.seams, stale)
    assert isinstance(second, Built)
    assert second.pr == 55  # the batch PR is reused, never re-created
    assert second.base == moved
    rebuild_calls = world.runner.calls[before:]
    # The rebuild push leased: --force-with-lease, no -u, no pr create;
    # the one gh child is the detection read.
    assert _pushes(world, before) == [
        [
            "git",
            "-C",
            str(_lane_path(world, batch.batch_id).resolve()),
            "push",
            "--force-with-lease",
            "origin",
            "queue/1",
        ]
    ]
    assert _gh_children(world, before) == [pr_list_head_argv("queue/1")]
    assert "create" not in [element for call in rebuild_calls for element in call]
    row = get_batch(world.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING
    assert row.base_sha == second.base
    assert row.head_sha == second.head


def test_build_tears_the_scratch_lane_down_and_releases_the_lease(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    lane = _lane_path(world, batch.batch_id).resolve()
    assert lane not in [Path(p) for p in _worktree_paths(world)]
    assert not lane.exists()
    # The lease file is gone; the local branch outlives the lane (D6).
    assert not lease_path(world.seams.home, "queue-1").exists()
    assert git_out("rev-parse", "--verify", "--quiet", "refs/heads/queue/1", cwd=world.main) != ""


def test_build_fires_no_hook_and_no_cargo(tmp_path: Path) -> None:
    world = _World(tmp_path)
    one = world.member("feat/one", 101, {"one.txt": "1\n"})
    entries = [world.enqueue(101, "feat/one", one)]
    batch = world.batch(entries)
    # A sentinel hook where the lane's commits would fire it: the
    # cherry-pick (a sequencer replay) must run neither pre-commit nor
    # commit-msg (design D4).
    hooks = world.main / ".git" / "hooks"
    hooks.mkdir(exist_ok=True)
    sentinel = tmp_path / "sentinel"
    hook = hooks / "pre-commit"
    hook.write_text(f"#!/usr/bin/env bash\ntouch {sentinel}\n", encoding="utf-8")
    hook.chmod(0o755)
    world.script_first_pr()
    outcome = build_batch(world.seams, batch)
    assert isinstance(outcome, Built)
    assert not sentinel.exists()
    assert not [c for c in world.runner.calls if c[0] in ("uv", "cargo")]


def test_render_batch_body_lists_members_in_landing_order() -> None:
    body = render_batch_body(
        branch="queue/7",
        base_sha="b" * 40,
        members=[(101, "a" * 40, "t1"), (102, "c" * 40, "t2")],
    )
    assert "queue/7" in body
    assert "b" * 40 in body
    assert "| 1 | #101 | `" + "a" * 40 + "` | `t1` |" in body
    assert "| 2 | #102 | `" + "c" * 40 + "` | `t2` |" in body
    assert "{" not in body
    assert "Closes" not in body  # the batch PR never closes an issue (D8)
