"""The stacked-PR rebase dance as one typed verb (design §10).

``rebase_stack`` is AGENTS §8's dance over injected seams: the guards,
``git fetch origin --prune``, ``git rebase --onto origin/main <tip>
<branch>``, the #1796 post-rebase verification pair, and
``git push --force-with-lease`` — never a plain ``--force``, never an
automatic conflict resolution. Every child is an argv list through the
runner; the typed outcomes and refusals carry the semantics.

Caller protocol for ``landed`` (D3): pass a **commit of origin/main** —
for a rebase-merged PR its rewritten tip (the PR's merge commit, or
``origin/main`` itself, which is its own ancestor). A tip that is not
an ancestor of ``origin/main`` is the typed refusal
``LandedTipNotAncestor``: the ancestor guard is pinned by design §10
and dispatch §11, and the landed branch's *original* tip is not an
ancestor after a rebase-merge, so the shell-dance spelling ("tip of the
branch that just landed") is refused by construction.
"""

from dataclasses import dataclass
from pathlib import Path
from typing import Literal, NoReturn

from harness.clock import Clock
from harness.config import main_checkout as config_main_checkout
from harness.errors import Refused, Tooling
from harness.logstore import EventKind, EventStore, append, make_event
from harness.pr.watch import RebaseConflict, log_script_intent, log_script_outcome
from harness.runner import RunResult, SubprocessRunner

#: The verb name every refusal event carries (D4's data shape, mirroring
#: ``GhClient.log_refusal``).
_VERB = "git_rebase_stack"


@dataclass(frozen=True)
class RebaseOutcome:
    """The dance's typed receipt (D12): one shape, discriminated by the
    booleans. ``dropped`` counts the duplicate commits the replay
    removed; ``failed_stage`` is set only when the verification pair
    failed (then ``verified``/``pushed`` are False — exit 1, a human
    continues)."""

    branch: str
    worktree: Path
    landed_tip: str
    pre_head: str
    head: str
    rewritten: bool
    dropped: int
    verified: bool
    pushed: bool
    failed_stage: Literal["fmt", "clippy"] | None


def _git(worktree: Path, *args: str) -> list[str]:
    """The ``git -C`` spelling every git child keeps (D2)."""
    return ["git", "-C", str(worktree), *args]


def _child(runner: SubprocessRunner, argv: list[str], *, cwd: Path | None = None) -> RunResult:
    """One child process; an unstartable binary is could-not-check (D2:
    every ``runner.run`` wrapped, the ``gates/status.py`` idiom)."""
    try:
        return runner.run(argv, cwd=cwd)
    except OSError as error:
        raise Tooling("the child process could not be spawned") from error


def _refuse(
    store: EventStore,
    clock: Clock,
    reason: str,
    *,
    branch: str,
    landed: str,
    worktree: Path | None,
) -> NoReturn:
    """One ``refusal`` event, then the typed refusal (D4)."""
    append(
        store,
        make_event(
            EventKind.REFUSAL,
            "harness",
            {
                "verb": _VERB,
                "reason_kind": reason,
                "branch": branch,
                "landed_tip": landed,
                "worktree": str(worktree) if worktree is not None else None,
            },
            clock=clock,
        ),
    )
    raise Refused(reason)


def _resolve_worktree(runner: SubprocessRunner, worktree: Path | None) -> Path:
    """``--worktree`` when given, else the checkout the runner sits in
    (D2 row 1; a spawn failure is could-not-check)."""
    if worktree is not None:
        return worktree
    try:
        return config_main_checkout(runner)
    except OSError as error:
        raise Tooling("the worktree resolution could not run") from error


def _head_sha(runner: SubprocessRunner, worktree: Path) -> str:
    result = _child(runner, _git(worktree, "rev-parse", "HEAD"))
    if result.returncode != 0:
        raise Tooling("git rev-parse HEAD failed")
    return result.stdout.decode().strip()


def _rev_list_count(runner: SubprocessRunner, worktree: Path, spec: str) -> int:
    result = _child(runner, _git(worktree, "rev-list", "--count", spec))
    if result.returncode != 0:
        raise Tooling("git rev-list --count failed")
    return int(result.stdout.decode().strip())


def _guard_branch(
    store: EventStore, clock: Clock, branch: str, *, landed: str, worktree: Path | None
) -> None:
    """The argument guard, before any child (D2 row 0)."""
    if branch == "main":
        _refuse(store, clock, "BranchIsMain", branch=branch, landed=landed, worktree=worktree)


def _guard_on_branch(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    worktree: Path,
    *,
    branch: str,
    landed: str,
) -> None:
    result = _child(runner, _git(worktree, "rev-parse", "--abbrev-ref", "HEAD"))
    if result.returncode != 0:
        raise Tooling("git rev-parse --abbrev-ref HEAD failed")
    if result.stdout.decode().strip() != branch:
        _refuse(
            store, clock, "WorktreeNotOnBranch", branch=branch, landed=landed, worktree=worktree
        )


def _guard_clean(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    worktree: Path,
    *,
    branch: str,
    landed: str,
) -> None:
    """The clean-tree guard runs before the fetch: a refusal performs
    zero network children (D2; ``pr-watch.sh rebase``'s same refusal)."""
    result = _child(runner, _git(worktree, "status", "--porcelain"))
    if result.stdout.strip():
        _refuse(store, clock, "DirtyWorktree", branch=branch, landed=landed, worktree=worktree)


def _fetch(runner: SubprocessRunner, store: EventStore, clock: Clock, worktree: Path) -> None:
    argv = _git(worktree, "fetch", "origin", "--prune")
    result = _child(runner, argv)
    log_script_outcome(store, clock, argv=argv, subcommand="fetch", returncode=result.returncode)
    if result.returncode != 0:
        raise Tooling("git fetch failed")


def _guard_landed_tip(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    worktree: Path,
    *,
    landed: str,
    branch: str,
) -> None:
    """After the fetch, so ``origin/main`` is the fetched tip (D2 row 5;
    a non-resolving tip also exits nonzero — the same refusal, D3)."""
    argv = _git(worktree, "merge-base", "--is-ancestor", landed, "origin/main")
    if _child(runner, argv).returncode != 0:
        _refuse(
            store, clock, "LandedTipNotAncestor", branch=branch, landed=landed, worktree=worktree
        )


def _abort_to_pre_state(
    runner: SubprocessRunner, store: EventStore, clock: Clock, worktree: Path, *, pre_head: str
) -> None:
    """The conflict path's only children (D5): abort, then verify the
    branch is byte-identical to its pre-rebase state."""
    argv = _git(worktree, "rebase", "--abort")
    result = _child(runner, argv)
    log_script_outcome(
        store, clock, argv=argv, subcommand="rebase-abort", returncode=result.returncode
    )
    if result.returncode != 0:
        raise Tooling("git rebase --abort failed")
    if _head_sha(runner, worktree) != pre_head:
        raise Tooling("the aborted rebase left the branch elsewhere")


def _rebase(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    worktree: Path,
    *,
    landed: str,
    branch: str,
    pre_head: str,
) -> None:
    argv = _git(worktree, "rebase", "--onto", "origin/main", landed, branch)
    log_script_intent(store, clock, argv=argv, subcommand="rebase")
    result = _child(runner, argv)
    log_script_outcome(store, clock, argv=argv, subcommand="rebase", returncode=result.returncode)
    if result.returncode != 0:
        _abort_to_pre_state(runner, store, clock, worktree, pre_head=pre_head)
        raise RebaseConflict()


def _verify_pair(
    runner: SubprocessRunner, store: EventStore, clock: Clock, worktree: Path
) -> Literal["fmt", "clippy"] | None:
    """The #1796 post-rebase verification pair at the rewritten tip
    (D7): ``cargo fmt`` bare (no compilation — the normative pair
    spelling), clippy through the worktree's own ``memory-gate.sh``
    copy. Recorded argv in tests; nothing compiles."""
    fmt_argv = ["cargo", "fmt", "--all", "--", "--check"]
    fmt = _child(runner, fmt_argv, cwd=worktree)
    log_script_outcome(store, clock, argv=fmt_argv, subcommand="fmt", returncode=fmt.returncode)
    if fmt.returncode != 0:
        return "fmt"
    gate_argv = [
        str(worktree / "scripts" / "memory-gate.sh"),
        "cargo",
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]
    log_script_intent(store, clock, argv=gate_argv, subcommand="clippy")
    clippy = _child(runner, gate_argv, cwd=worktree)
    log_script_outcome(
        store, clock, argv=gate_argv, subcommand="clippy", returncode=clippy.returncode
    )
    if clippy.returncode != 0:
        return "clippy"
    return None


def _push(
    runner: SubprocessRunner, store: EventStore, clock: Clock, worktree: Path, *, branch: str
) -> None:
    """``--force-with-lease`` and nothing else (D10; the ``pr open``
    intent/outcome pattern)."""
    argv = _git(worktree, "push", "--force-with-lease", "origin", branch)
    log_script_intent(store, clock, argv=argv, subcommand="push")
    result = _child(runner, argv)
    log_script_outcome(store, clock, argv=argv, subcommand="push", returncode=result.returncode)
    if result.returncode != 0:
        raise Tooling("git push failed")


def rebase_stack(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    *,
    landed: str,
    branch: str,
    worktree: Path | None,
) -> RebaseOutcome:
    """The stacked-PR rebase dance (D2's ordered child table).

    Guards first (zero children on a refusal, zero network children on
    the dirty-tree refusal), then fetch, the ancestor guard, the rebase
    past the landed tip, the counts, the pair and the push. A conflict
    aborts the rebase — the branch restored exactly, ``RebaseConflict``
    raised, nothing pushed (a human takes over). An unmoved branch is
    the up-to-date skip: no replay, so no pair and no push (D11).
    """
    _guard_branch(store, clock, branch, landed=landed, worktree=worktree)
    resolved = _resolve_worktree(runner, worktree)
    _guard_on_branch(runner, store, clock, resolved, branch=branch, landed=landed)
    _guard_clean(runner, store, clock, resolved, branch=branch, landed=landed)
    _fetch(runner, store, clock, resolved)
    _guard_landed_tip(runner, store, clock, resolved, landed=landed, branch=branch)
    pre_head = _head_sha(runner, resolved)
    _rebase(runner, store, clock, resolved, landed=landed, branch=branch, pre_head=pre_head)
    head = _head_sha(runner, resolved)
    dropped = _rev_list_count(runner, resolved, f"origin/main..{pre_head}") - _rev_list_count(
        runner, resolved, f"origin/main..{head}"
    )
    rewritten = head != pre_head
    if not rewritten:
        return RebaseOutcome(
            branch=branch,
            worktree=resolved,
            landed_tip=landed,
            pre_head=pre_head,
            head=head,
            rewritten=False,
            dropped=dropped,
            verified=False,
            pushed=False,
            failed_stage=None,
        )
    failed_stage = _verify_pair(runner, store, clock, resolved)
    if failed_stage is not None:
        return RebaseOutcome(
            branch=branch,
            worktree=resolved,
            landed_tip=landed,
            pre_head=pre_head,
            head=head,
            rewritten=True,
            dropped=dropped,
            verified=False,
            pushed=False,
            failed_stage=failed_stage,
        )
    _push(runner, store, clock, resolved, branch=branch)
    return RebaseOutcome(
        branch=branch,
        worktree=resolved,
        landed_tip=landed,
        pre_head=pre_head,
        head=head,
        rewritten=True,
        dropped=dropped,
        verified=True,
        pushed=True,
        failed_stage=None,
    )
