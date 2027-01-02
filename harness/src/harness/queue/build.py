"""The batch build (stage-1 chunk-2 plan §5): the scratch lane through
the lifecycle ``create`` (doctor first, lease minted), the picks in
landing order with the drops and ejections of D3/D4/D5, the push and
the batch PR through ``pr_open`` (called, never re-implemented), the
guarded ``teardown``, and the ledger transition to ``testing``.

Nothing here lands (P1): no ``pr_merge`` call exists in this package
and none is added. The queue pushes only its own ``queue/<n>`` branch
— ``-u`` on a lane the remote has not seen, ``--force-with-lease`` on
a lane the remote's branch does not contain (a rebuild, or a retry
after a failure). Every effect is claimed by a chunk-1 conditional
store write first; a lost claim touches nothing (D11/D15), and a
failure after a won claim gives the claim back with the lane torn
down, so the row stays resumable (design §7). Every writing git child
rides :mod:`harness.queue.git`'s intent/outcome logging; the queue's
own story rides the ``dispatch.queue`` NOTEs of D14."""

from pathlib import Path

from harness.cache.target_dir import resolve_slug
from harness.errors import HarnessError
from harness.pr.open import ExistingPr, OpenedPr, pr_open, push_branch, push_mode_of
from harness.queue.body import render_batch_body
from harness.queue.git import (
    Conflict,
    fetch_member_head,
    member_commit_count,
    member_is_linear,
    pick_member,
    read_head,
    reset_to,
)
from harness.queue.outcomes import Aborted, AbortReason, Built, NotMine
from harness.queue.rows import BatchState, EntryState, QueueBatch
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import (
    BatchPatch,
    EntryPatch,
    abort_batch,
    claim_build,
    eject_entry,
    members_of,
    release_claim,
    renumber_members,
    transition_batch,
    transition_entry,
)
from harness.worktrees.leases import release_lease
from harness.worktrees.lifecycle import WorktreeCreated, create, teardown

#: The claim actor of this chunk's effects (the walk-less driver of
#: chunk 3 passes its own through :func:`advance`).
QUEUE_ACTOR = "queue"


def _run_id(batch: QueueBatch) -> str:
    return f"queue-{batch.batch_id}"


def _open_lane(seams: QueueSeams, batch: QueueBatch) -> tuple[WorktreeCreated, str]:
    """The scratch lane (D6/D7) and the batch's base. The lifecycle's
    ``create`` — doctor first, fetch, lease minted — re-adds the lane
    on the batch's branch whenever that branch already exists (a
    rebuild, or a retry after a failure: the branch is the batch's own
    and is never a reused name); the lane is then reset hard to
    ``origin/main`` whatever ``create`` found, so no earlier pick can
    survive under the new ones. The head after that reset IS the base
    — read where the picks land, never as a second ``origin/main``
    read somewhere else."""
    lane = create(
        seams.main_checkout,
        batch.branch,
        parent=seams.main_checkout.parent,
        runner=seams.runner,
        leases_home=seams.home,
        clock=seams.clock,
        store=seams.store,
        scratch_dir=seams.scratch_dir,
        run_id=_run_id(batch),
        stage=0,
        resume=True,
        target_env=seams.target_env,
    )
    base = reset_to(seams.runner, seams.store, seams.clock, lane.path, base="origin/main")
    return lane, base


def _lane_left_behind(seams: QueueSeams, batch: QueueBatch) -> None:
    """The lane outlived the build's disposal: a NOTE, never a failure
    — it holds nothing of value and the doctor sweeps it (§5 step 7)."""
    queue_note(
        seams, {"action": "teardown_refused", "batch_id": batch.batch_id, "branch": batch.branch}
    )


def _release_and_teardown(seams: QueueSeams, batch: QueueBatch, lane_path: Path) -> None:
    """The lease released first (D6), then the guarded teardown. Either
    one refusing is :func:`_lane_left_behind`, never a build failure."""
    try:
        slug = resolve_slug(seams.main_checkout, batch.branch, seams.runner, env=seams.target_env)
        release_lease(seams.home, slug)
        teardown(
            seams.main_checkout,
            lane_path,
            parent=seams.main_checkout.parent,
            runner=seams.runner,
            leases_home=seams.home,
            proc_root=seams.proc_root,
            store=seams.store,
            clock=seams.clock,
            run_id=_run_id(batch),
        )
    except HarnessError:
        _lane_left_behind(seams, batch)


def _discard_lane(seams: QueueSeams, batch: QueueBatch, lane_path: Path) -> None:
    """A failed lane's disposal: its picks are worth nothing (the retry
    replays them) and the guarded ``teardown`` refuses a branch with
    unpushed commits — so the lane goes back to ``origin/main`` first
    (the reset also clears a pick left mid-conflict), then the lease is
    released and the teardown runs. A refused reset leaves the lane
    AND its lease for the operator: git is broken there, and nothing
    is forced around the guards."""
    try:
        reset_to(seams.runner, seams.store, seams.clock, lane_path, base="origin/main")
    except HarnessError:
        _lane_left_behind(seams, batch)
        return
    _release_and_teardown(seams, batch, lane_path)


def _abandon(
    seams: QueueSeams, batch: QueueBatch, *, lane: WorktreeCreated | None, actor: str
) -> None:
    """The failure path (design §7: a failure at any read or write
    leaves the row resumable): a lane that was created is discarded,
    and the claim goes back — the next actor's poll claims the free
    row and retries (D10). Best-effort by construction: the disposal's
    refusals are NOTEs, so nothing here replaces the build's own
    error."""
    if lane is not None:
        _discard_lane(seams, batch, lane.path)
    release_claim(seams.ledger, batch.batch_id, actor=actor, clock=seams.clock)
    queue_note(seams, {"action": "release", "batch_id": batch.batch_id, "step": "build"})


def _drop_member(seams: QueueSeams, batch: QueueBatch, pr: int, *, detail: str) -> None:
    """D3: the member cannot be picked, and drops before any pick. Its
    head moved at build time (its own walk re-enqueues on the new head,
    chunk 4), or its recorded head is already on ``main`` — a PR merged
    outside the queue, with nothing left to land."""
    changed = transition_entry(
        seams.ledger,
        pr,
        sources=frozenset({EntryState.BATCHED}),
        target=EntryState.DROPPED,
        clock=seams.clock,
        patch=EntryPatch(eject_detail=detail, leave_batch=True),
    )
    if changed:
        queue_note(
            seams,
            {"action": "drop", "batch_id": batch.batch_id, "pr": pr, "detail": detail},
        )


def _eject_member(
    seams: QueueSeams, batch: QueueBatch, pr: int, *, reason: str, detail: str
) -> None:
    """The ejection of D4/D5: the entry leaves with its evidence and
    leaves the batch (the batch goes on without it; the survivors'
    positions are re-set to the picked order); the NOTE keeps the
    linkage."""
    changed = eject_entry(
        seams.ledger,
        pr,
        reason=reason,
        detail=detail,
        clock=seams.clock,
        leave_batch=True,
    )
    if changed:
        queue_note(
            seams,
            {
                "action": "eject",
                "batch_id": batch.batch_id,
                "pr": pr,
                "reason": reason,
                "detail": detail,
            },
        )


def _pick_members(
    seams: QueueSeams, batch: QueueBatch, base: str, lane_path: Path
) -> list[tuple[int, str, str]]:
    """The member loop (§5 step 4): fetch, drift-drop, the drop of a
    head already on ``main``, linearity-eject, pick — each in position
    order; a conflict ejects and continues.
    Returns the picked ``(pr, head, tree)`` rows in landing order."""
    picked: list[tuple[int, str, str]] = []
    tip = base
    for position, member in enumerate(members_of(seams.ledger, batch.batch_id), start=1):
        head = fetch_member_head(
            seams.runner, seams.store, seams.clock, seams.main_checkout, member.pr
        )
        if head != member.head_sha:
            _drop_member(seams, batch, member.pr, detail="head_moved_at_build")
            continue
        if member_commit_count(seams.runner, seams.main_checkout, head) == 0:
            _drop_member(seams, batch, member.pr, detail="head_on_main")
            continue
        if not member_is_linear(seams.runner, seams.main_checkout, head):
            _eject_member(
                seams,
                batch,
                member.pr,
                reason="non_linear",
                detail=f"merge commit in origin/main..{head}",
            )
            continue
        outcome = pick_member(
            seams.runner, seams.store, seams.clock, lane_path, head=head, pre_tip=tip
        )
        if isinstance(outcome, Conflict):
            _eject_member(
                seams,
                batch,
                member.pr,
                reason="conflict",
                detail=f"cherry-pick of {head} conflicted",
            )
            continue
        tip = outcome.tip
        picked.append((member.pr, head, outcome.tree))
        queue_note(
            seams,
            {
                "action": "pick",
                "batch_id": batch.batch_id,
                "pr": member.pr,
                "position": position,
            },
        )
    return picked


def _push_and_open(
    seams: QueueSeams,
    batch: QueueBatch,
    lane_path: Path,
    picked: list[tuple[int, str, str]],
    base: str,
) -> int:
    """§5 step 6 (D7/D8): the batch PR through ``pr_open``, its body
    riding ``--body-file`` (written under ``<home>/runs/queue-<id>/`).
    The push is keyed on the REMOTE, never on the ledger's ``pr``: the
    ledger is written last (step 8), so after a crash it lags what the
    remote already carries. A lane the remote's branch does not contain
    — a rebuild, or a retry after a failure — leases its push
    (``push_mode_of``, the ship's own resume-after-a-crash rule):
    through ``pr_open`` itself when no PR exists yet, through
    ``push_branch`` when ``pr_open`` returns the existing PR without
    pushing."""
    title = "queue: " + ", ".join(f"#{pr}" for pr, _, _ in picked) + " → main"
    body_path = seams.home / "runs" / _run_id(batch) / "batch-body.md"
    body_path.parent.mkdir(parents=True, exist_ok=True)
    body_path.write_text(
        render_batch_body(branch=batch.branch, base_sha=base, members=picked),
        encoding="utf-8",
    )
    mode = push_mode_of(seams.runner, lane_path, batch.branch)
    opened = pr_open(
        seams.client,
        seams.runner,
        lane_path,
        title=title,
        body_path=body_path,
        draft=False,
        push_mode=mode,
    )
    rebuilt = mode == "force-with-lease"
    if rebuilt and isinstance(opened, ExistingPr):
        push_branch(
            seams.runner,
            lane_path,
            batch.branch,
            force_lease=True,
            store=seams.store,
            clock=seams.clock,
            sleeper=seams.sleeper,
        )
    queue_note(
        seams,
        {"action": "push", "batch_id": batch.batch_id, "branch": batch.branch, "rebuild": rebuilt},
    )
    if isinstance(opened, OpenedPr):
        queue_note(seams, {"action": "open", "batch_id": batch.batch_id, "pr": opened.number})
    return opened.number


def build_batch(
    seams: QueueSeams, batch: QueueBatch, *, actor: str = QUEUE_ACTOR
) -> Built | Aborted | NotMine:
    """The build procedure (§5): claim, lane, base, picks, push and
    open, teardown, the conditional transition to ``testing``. A lost
    claim or a lost transition is :class:`NotMine` — the loser created
    nothing (D15) or left the PR open for the winner (step 8). A
    failure after a won claim re-raises through :func:`_abandon`: the
    claim goes back and the lane is gone, so the row is due again."""
    if not claim_build(seams.ledger, batch.batch_id, actor=actor, clock=seams.clock):
        return NotMine()
    queue_note(seams, {"action": "claim", "batch_id": batch.batch_id, "actor": actor})
    lane: WorktreeCreated | None = None
    try:
        lane, base = _open_lane(seams, batch)
        picked = _pick_members(seams, batch, base, lane.path)
        if not picked:
            _release_and_teardown(seams, batch, lane.path)
            abort_batch(
                seams.ledger,
                batch.batch_id,
                note=AbortReason.NO_MEMBERS.value,
                clock=seams.clock,
            )
            queue_note(
                seams,
                {
                    "action": "abort",
                    "batch_id": batch.batch_id,
                    "note": AbortReason.NO_MEMBERS.value,
                },
            )
            return Aborted(reason=AbortReason.NO_MEMBERS)
        queue_note(seams, {"action": "build", "batch_id": batch.batch_id, "members": len(picked)})
        renumber_members(
            seams.ledger, batch.batch_id, [pr for pr, _, _ in picked], clock=seams.clock
        )
        pr = _push_and_open(seams, batch, lane.path, picked, base)
        head = read_head(seams.runner, lane.path)
        _release_and_teardown(seams, batch, lane.path)
    except BaseException:
        _abandon(seams, batch, lane=lane, actor=actor)
        raise
    changed = transition_batch(
        seams.ledger,
        batch.batch_id,
        sources=frozenset({BatchState.BUILDING}),
        target=BatchState.TESTING,
        clock=seams.clock,
        patch=BatchPatch(
            pr=pr,
            head_sha=head,
            tips=tuple(tree for _, _, tree in picked),
            base_sha=base,
        ),
    )
    if not changed:
        queue_note(seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "build"})
        return NotMine()
    return Built(pr=pr, head=head, tips=tuple(tree for _, _, tree in picked), base=base)
