"""The guarded lifecycle verbs (design §9, D7/D8): create, prewarm,
teardown — the only code in the package that removes a worktree, and it
never removes in bulk.

The teardown guard list is module data; ``teardown`` evaluates every
named guard twice over freshly collected facts — once on entry and once
immediately before the removal (the doctor's own discipline,
worktree-doctor.sh:279-288) — and logs each evaluation's per-guard
verdicts (P5). The removal is exactly
``git -C <main checkout> worktree remove --force <absolute path>``
followed by a ``git worktree list`` confirmation (AGENTS §8); there is
no ``rm -rf``, no ``rmtree``, no bulk loop anywhere in this package.
"""

import enum
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from pathlib import Path

from harness.cache.target_dir import is_warm, resolve_slug, resolve_target_dir
from harness.clock import Clock
from harness.config import PREWARM_TIMEOUT_SECONDS
from harness.errors import Refused, Tooling
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import SubprocessRunner
from harness.worktrees.collect import contained_in_origin_main
from harness.worktrees.doctor import check as doctor_check
from harness.worktrees.leases import lease_is_live, lease_path, mint_lease


@dataclass(frozen=True)
class WorktreeCreated:
    """The ``wt create`` payload (design §9)."""

    path: Path
    branch: str
    head: str
    target_dir: Path


@dataclass(frozen=True)
class TeardownRemoved:
    """The ``wt teardown`` payload: the removal was confirmed."""

    path: Path
    branch: str | None
    deleted_branch: bool


# --- prewarm outcomes (D8: typed, one per design §9) ---


@dataclass(frozen=True)
class Warmed:
    seconds: float


@dataclass(frozen=True)
class AlreadyWarm:
    pass


@dataclass(frozen=True)
class GateTimeout:
    elapsed: float


@dataclass(frozen=True)
class BuildFailed:
    output: str


PrewarmOutcome = Warmed | AlreadyWarm | GateTimeout | BuildFailed


# --- teardown guards as data (D7) ---


class GuardRefusal(enum.StrEnum):
    """The typed refusal variant of each named guard."""

    NOT_UNDER_PARENT = "NOT_UNDER_PARENT"
    MAIN_BRANCH = "MAIN_BRANCH"
    LIVE_LEASE = "LIVE_LEASE"
    DIRTY_TREE = "DIRTY_TREE"
    UNPUSHED = "UNPUSHED"


@dataclass(frozen=True)
class TeardownFacts:
    """The facts the guards read over, freshly collected per evaluation."""

    path: Path
    parent: Path
    branch: str | None
    lease_live: bool
    clean: bool
    contained: bool
    upstream_sha: str | None
    head: str | None
    force: bool
    reason: str | None


def guard_not_main_branch(facts: TeardownFacts) -> GuardRefusal | None:
    if facts.branch is None or facts.branch == "main":
        return GuardRefusal.MAIN_BRANCH
    return None


def guard_path_under_parent(facts: TeardownFacts) -> GuardRefusal | None:
    resolved = facts.path.resolve()
    parent = facts.parent.resolve()
    # The flat suffix law (#395): taskboard-WT-<branch with / replaced>.
    if resolved.is_relative_to(parent) and resolved.name.startswith("taskboard-WT-"):
        return None
    return GuardRefusal.NOT_UNDER_PARENT


def guard_no_live_lease(facts: TeardownFacts) -> GuardRefusal | None:
    if facts.lease_live:
        return GuardRefusal.LIVE_LEASE
    return None


def guard_clean_tree(facts: TeardownFacts) -> GuardRefusal | None:
    """Porcelain empty — bypassed only by ``--force --reason <text>``
    (design §9). An unreadable tree is not clean (fail-safe)."""
    if facts.clean or (facts.force and facts.reason is not None):
        return None
    return GuardRefusal.DIRTY_TREE


def guard_nothing_unpushed(facts: TeardownFacts) -> GuardRefusal | None:
    """``contained or upstream_sha == head`` — design §9's exact
    disjunction; an unprovable head refuses (fail-safe)."""
    if facts.contained:
        return None
    pushed = (
        facts.upstream_sha is not None
        and facts.head is not None
        and facts.upstream_sha == facts.head
    )
    if pushed:
        return None
    return GuardRefusal.UNPUSHED


#: The guard list, in evaluation order. The branch guard observes the
#: anchor checkout first (its name is not ``taskboard-WT-*``, so the
#: path guard's shape must never mask the MAIN_BRANCH refusal); a lane
#: outside the parent carries a non-main branch, so its NOT_UNDER_PARENT
#: case is still observed.
GuardFn = Callable[[TeardownFacts], "GuardRefusal | None"]
GUARDS: tuple[tuple[str, GuardFn], ...] = (
    ("not_main_branch", guard_not_main_branch),
    ("path_under_parent", guard_path_under_parent),
    ("no_live_lease", guard_no_live_lease),
    ("clean_tree", guard_clean_tree),
    ("nothing_unpushed", guard_nothing_unpushed),
)


def evaluate_guards(facts: TeardownFacts) -> tuple[tuple[str, GuardRefusal | None], ...]:
    """Run the guard list in order; per-guard verdicts (D7's data)."""
    return tuple((name, guard(facts)) for name, guard in GUARDS)


def _log_guards(
    store: EventStore,
    clock: Clock,
    facts: TeardownFacts,
    evaluation: str,
    run_id: str | None,
    pr: int | None,
) -> None:
    """One refusal-or-note event with every guard's value (P5, D7)."""
    verdicts = evaluate_guards(facts)
    refused = any(refusal is not None for _, refusal in verdicts)
    data: dict[str, object] = {
        "verb": "wt.teardown",
        "guards": {
            name: (refusal.value if refusal is not None else None) for name, refusal in verdicts
        },
        "evaluation": evaluation,
    }
    if pr is not None:
        data["pr"] = pr
    event = make_event(
        EventKind.REFUSAL if refused else EventKind.NOTE,
        "harness",
        data,
        clock=clock,
        run_id=run_id,
    )
    append(store, event)


def _refuse_first(verdicts: tuple[tuple[str, GuardRefusal | None], ...]) -> None:
    """Refuse on the first guard that fired (D7's ordered list). The
    per-guard verdicts rode the refusal event :func:`_log_guards` wrote,
    so the raised error needs no payload — the error document's kind
    stays ``Refused``."""
    for _name, refusal in verdicts:
        if refusal is not None:
            raise Refused(refusal.value)


def collect_teardown_facts(
    main_checkout: Path,
    path: Path,
    *,
    parent: Path,
    runner: SubprocessRunner,
    leases_home: Path,
    proc_root: Path,
    force: bool,
    reason: str | None,
) -> TeardownFacts:
    """Fresh facts for one guard evaluation (D7: no cached facts, so the
    second evaluation re-reads the tree)."""
    main = main_checkout.resolve()
    resolved = path.resolve()
    branch_out = runner.run(["git", "-C", str(resolved), "branch", "--show-current"])
    branch = branch_out.stdout.decode(errors="replace").strip() or None
    if branch_out.returncode != 0:
        branch = None
    head: str | None = None
    clean = False
    contained = False
    upstream: str | None = None
    lease_live = False
    if branch is not None:
        head_out = runner.run(["git", "-C", str(resolved), "rev-parse", "HEAD"])
        head = (
            head_out.stdout.decode(errors="replace").strip() if head_out.returncode == 0 else None
        )
        status = runner.run(["git", "-C", str(resolved), "status", "--porcelain"])
        clean = status.returncode == 0 and status.stdout.strip() == b""
        if head is not None:
            contained = contained_in_origin_main(runner, main, head)
        upstream_out = runner.run(
            [
                "git",
                "-C",
                str(main),
                "rev-parse",
                "--verify",
                "--quiet",
                f"refs/remotes/origin/{branch}",
            ]
        )
        upstream = (
            upstream_out.stdout.decode(errors="replace").strip()
            if upstream_out.returncode == 0
            else None
        )
        slug = resolve_slug(main, branch, runner)
        lease_live = lease_is_live(lease_path(leases_home, slug), proc_root)
    return TeardownFacts(
        path=resolved,
        parent=parent.resolve(),
        branch=branch,
        lease_live=lease_live,
        clean=clean,
        contained=contained,
        upstream_sha=upstream,
        head=head,
        force=force,
        reason=reason,
    )


def teardown(
    main_checkout: Path,
    path: Path,
    *,
    parent: Path,
    runner: SubprocessRunner,
    leases_home: Path,
    proc_root: Path,
    store: EventStore,
    clock: Clock,
    run_id: str | None = None,
    force: bool = False,
    reason: str | None = None,
    delete_branch: bool = False,
    pr: int | None = None,
) -> TeardownRemoved:
    """The guarded per-path removal (design §9): guards evaluated twice
    over fresh facts, the exact removal argv, the list confirmation."""
    main = main_checkout.resolve()
    resolved = path.resolve()
    entry = collect_teardown_facts(
        main,
        resolved,
        parent=parent,
        runner=runner,
        leases_home=leases_home,
        proc_root=proc_root,
        force=force,
        reason=reason,
    )
    _log_guards(store, clock, entry, "entry", run_id, pr)
    _refuse_first(evaluate_guards(entry))
    pre_removal = collect_teardown_facts(
        main,
        resolved,
        parent=parent,
        runner=runner,
        leases_home=leases_home,
        proc_root=proc_root,
        force=force,
        reason=reason,
    )
    _log_guards(store, clock, pre_removal, "pre-removal", run_id, pr)
    _refuse_first(evaluate_guards(pre_removal))

    removal = runner.run(["git", "-C", str(main), "worktree", "remove", "--force", str(resolved)])
    if removal.returncode != 0:
        raise Tooling("git worktree remove failed")
    listing = runner.run(["git", "-C", str(main), "worktree", "list", "--porcelain"])
    registered = [
        line.removeprefix("worktree ").strip()
        for line in listing.stdout.decode(errors="replace").splitlines()
        if line.startswith("worktree ")
    ]
    if listing.returncode != 0 or str(resolved) in registered:
        raise Tooling("git worktree list confirmation failed")

    deleted = False
    if delete_branch:
        if pre_removal.contained and pre_removal.branch is not None:
            dropped = runner.run(["git", "-C", str(main), "branch", "-d", pre_removal.branch])
            if dropped.returncode != 0:
                raise Tooling("git branch -d failed")
            deleted = True
        else:
            raise Refused("delete-branch-uncontained")
    return TeardownRemoved(path=resolved, branch=pre_removal.branch, deleted_branch=deleted)


def create(
    main_checkout: Path,
    branch: str,
    *,
    parent: Path,
    runner: SubprocessRunner,
    leases_home: Path,
    clock: Clock,
    store: EventStore,
    scratch_dir: Path,
    run_id: str | None = None,
    stage: int | None = None,
    resume: bool = False,
    target_env: Mapping[str, str] | None = None,
) -> WorktreeCreated:
    """``wt create --branch`` (design §9): the doctor first (a nonzero
    exit refuses before any worktree is created), fetch, the existence
    refusal unless ``--resume``, then the explicit start-point add
    (#1185) and the lease."""
    main = main_checkout.resolve()
    try:
        doctor_check(main, runner, scratch_dir)
    except Refused as refused:
        append(
            store,
            make_event(
                EventKind.REFUSAL,
                "harness",
                {
                    "verb": "wt.create",
                    "reason": refused.reason,
                    "detail": dict(refused.detail()),
                },
                clock=clock,
                run_id=run_id,
            ),
        )
        raise
    fetched = runner.run(["git", "-C", str(main), "fetch", "origin", "--prune"])
    if fetched.returncode != 0:
        raise Tooling("git fetch origin --prune failed")
    local = runner.run(
        ["git", "-C", str(main), "rev-parse", "--verify", "--quiet", f"refs/heads/{branch}"]
    )
    remote = runner.run(
        [
            "git",
            "-C",
            str(main),
            "rev-parse",
            "--verify",
            "--quiet",
            f"refs/remotes/origin/{branch}",
        ]
    )
    exists = local.returncode == 0 or remote.returncode == 0
    if exists and not resume:
        raise Refused("branch-exists")
    try:
        slug = resolve_slug(main, branch, runner, env=target_env)
    except Tooling as error:
        raise Refused("bad-branch-name") from error
    target_dir = resolve_target_dir(main, branch, runner, env=target_env)
    tip = runner.run(["git", "-C", str(main), "rev-parse", "origin/main"])
    if tip.returncode != 0:
        raise Tooling("origin/main unresolvable")
    head = tip.stdout.decode(errors="replace").strip()

    wt_path = (parent.resolve() / f"taskboard-WT-{slug}").resolve()
    argv = (
        ["git", "-C", str(main), "worktree", "add", str(wt_path), branch]
        if exists and resume
        else ["git", "-C", str(main), "worktree", "add", "-b", branch, str(wt_path), "origin/main"]
    )
    added = runner.run(argv)
    if added.returncode != 0:
        raise Tooling("git worktree add failed")
    mint_lease(leases_home, slug, run_id=run_id or "", stage=stage or 0, clock=clock)
    return WorktreeCreated(path=wt_path, branch=branch, head=head, target_dir=target_dir)


def prewarm(
    main_checkout: Path,
    branch: str,
    *,
    runner: SubprocessRunner,
    clock: Clock,
    store: EventStore,
    target_env: Mapping[str, str] | None = None,
    run_id: str | None = None,
) -> PrewarmOutcome:
    """``wt prewarm --branch`` (D8): the dispatch law's §6 spelling
    verbatim, under the memory gate; recorded, never executed, in tests."""
    main = main_checkout.resolve()
    target_dir = resolve_target_dir(main, branch, runner, env=target_env)
    warm_before = is_warm(target_dir)
    if warm_before:
        append(
            store,
            make_event(
                EventKind.NOTE,
                "harness",
                {"verb": "wt.prewarm", "warm_before": True, "target_dir": str(target_dir)},
                clock=clock,
                run_id=run_id,
            ),
        )
        return AlreadyWarm()
    # The law's exact spelling (docs/agent_dispatch.org §6): the branch
    # target dir, the gate script, nextest --no-run; env(1) rides the
    # inherited environment unchanged (D15).
    argv = [
        "env",
        f"CARGO_TARGET_DIR={target_dir}",
        str(main / "scripts" / "memory-gate.sh"),
        "cargo",
        "nextest",
        "run",
        "--workspace",
        "--no-run",
    ]
    before = clock.now()
    result = runner.run(argv)
    after = clock.now()
    elapsed = (after - before).total_seconds()
    if elapsed > PREWARM_TIMEOUT_SECONDS:
        outcome: PrewarmOutcome = GateTimeout(elapsed=elapsed)
    elif result.returncode == 0:
        outcome = Warmed(seconds=elapsed)
    else:
        outcome = BuildFailed(
            output=result.stdout.decode(errors="replace") + result.stderr.decode(errors="replace")
        )
    # The warm mark in the ledger: the gate.run event is the record
    # until chunk 8's ledger lands (D8's recorded decision); a build
    # failure's output rides the event (the logstore spills > 4 KiB).
    data: dict[str, object] = {
        "argv": argv,
        "exit": result.returncode,
        "seconds": elapsed,
        "warm_before": warm_before,
    }
    if isinstance(outcome, BuildFailed):
        data["output"] = outcome.output
    append(
        store,
        make_event(
            EventKind.GATE_RUN,
            "harness",
            data,
            clock=clock,
            run_id=run_id,
        ),
    )
    return outcome
