"""The collected per-worktree facts (design §9, plan D1).

Read-only: every git call carries an explicit ``-C <absolute path>``
(the runner has no cwd seam), all paths are resolved before
composition (the path-duality fact, design §1 fact 1), and anything
expressible against the main checkout runs there — a stale
registration with a deleted dir still gets facts. ``status
--porcelain`` is the only per-worktree call: it reads that worktree's
index and working tree.
"""

from collections.abc import Mapping
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path

from harness.cache.target_dir import TargetDirFacts, target_dir_facts
from harness.config import REPOSITORY_SLUG
from harness.errors import Tooling
from harness.gh.client import GhClient, optional_str, required_int, required_str, rows_of
from harness.gh.pulls import Check, pull_checks
from harness.runner import SubprocessRunner
from harness.worktrees.leases import lease_is_live, lease_path
from harness.worktrees.proc_scan import cwd_occupied, scan_cwds


@dataclass(frozen=True)
class PrSummary:
    """The branch's PR identity (``gh pr list``'s field set, D11)."""

    number: int
    state: str
    merge_state_status: str


@dataclass(frozen=True)
class CheckRollup:
    """The PR's checks counted by state (design §9's roll-up)."""

    total: int
    success: int
    pending: int
    failed: int


@dataclass(frozen=True)
class WorktreeFacts:
    """Everything the status table and the classifiers rest on.

    ``path_under_parent``/``flat_named`` carry the foreign-shape
    determination so :func:`harness.worktrees.status.classify` stays
    pure (no path I/O in a classifier); ``proc_cwds`` is consumed here,
    not stored (D1).
    """

    path: Path
    name: str
    registered: bool
    path_under_parent: bool
    flat_named: bool
    branch: str | None = None
    head: str | None = None
    bare: bool = False
    detached: bool = False
    locked: bool = False
    prunable: bool = False
    dir_exists: bool = False
    dirty: bool = False
    untracked_count: int = 0
    unique_commits: int = 0
    contained: bool = False
    at_tip: bool = False
    upstream_sha: str | None = None
    ahead: int = 0
    behind: int = 0
    pushed: bool = False
    registered_mtime: datetime | None = None
    pr: PrSummary | None = None
    checks: CheckRollup | None = None
    lease_live: bool = False
    cwd_occupied: bool = False
    target: TargetDirFacts | None = None


@dataclass(frozen=True)
class _RegisteredRow:
    """One parsed ``worktree list --porcelain`` block."""

    path: Path
    head: str | None
    branch: str | None
    bare: bool
    detached: bool
    locked: bool
    prunable: bool


def _parse_porcelain(text: str) -> list[_RegisteredRow]:
    rows: list[_RegisteredRow] = []
    for block in text.split("\n\n"):
        lines = [line for line in block.splitlines() if line]
        if not lines:
            continue
        path: Path | None = None
        head: str | None = None
        branch: str | None = None
        bare = detached = locked = prunable = False
        for line in lines:
            key, _, value = line.partition(" ")
            match key:
                case "worktree":
                    path = Path(value)
                case "HEAD":
                    head = value
                case "branch":
                    branch = value.removeprefix("refs/heads/")
                case "bare":
                    bare = True
                case "detached":
                    detached = True
                case "locked":
                    locked = True
                case "prunable":
                    prunable = True
        if path is None:
            raise Tooling("worktree list --porcelain block carried no worktree line")
        rows.append(
            _RegisteredRow(
                path=path,
                head=head,
                branch=branch,
                bare=bare,
                detached=detached,
                locked=locked,
                prunable=prunable,
            )
        )
    return rows


def _out(result_result: SubprocessRunner, argv: list[str]) -> str:
    """Run a git call and return its trimmed stdout (empty on failure)."""
    result = result_result.run(argv)
    return result.stdout.decode(errors="replace").strip() if result.returncode == 0 else ""


def _git_int(runner: SubprocessRunner, argv: list[str]) -> int:
    result = runner.run(argv)
    if result.returncode != 0:
        return 0
    try:
        return int(result.stdout.decode(errors="replace").strip())
    except ValueError:
        return 0


def contained_in_origin_main(runner: SubprocessRunner, main: Path, head: str) -> bool:
    """The doctor's exact predicate (worktree-doctor.sh:368-382): a strict
    git ancestor OR patch-equivalent under ``git cherry`` (``-`` lines,
    zero ``+`` lines) — main is rebase-merged, so ancestor-only would
    misread landed branches. Shared with the teardown guards."""
    ancestor = ["git", "-C", str(main), "merge-base", "--is-ancestor", head, "origin/main"]
    if runner.run(ancestor).returncode == 0:
        return True
    cherry = _out(runner, ["git", "-C", str(main), "cherry", "origin/main", head])
    lines = cherry.splitlines()
    return (
        bool(lines)
        and any(line.startswith("-") for line in lines)
        and not any(line.startswith("+") for line in lines)
    )


_PR_LIST_FIELDS = "number,state,mergeStateStatus"


def pr_list_argv(branch: str) -> list[str]:
    """The branch → PR read (D11): empty array = no PR, typed clean —
    never the retried ``gh pr view`` Transport that would conflate
    "no PR" with "could not check"."""
    return [
        "gh",
        "pr",
        "list",
        "--head",
        branch,
        "--state",
        "all",
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        _PR_LIST_FIELDS,
    ]


def _rollup(checks: tuple[Check, ...]) -> CheckRollup:
    return CheckRollup(
        total=len(checks),
        success=sum(check.state == "SUCCESS" for check in checks),
        pending=sum(check.state == "PENDING" for check in checks),
        failed=sum(check.state == "FAILURE" for check in checks),
    )


def collect_pr(branch: str, gh: GhClient) -> tuple[PrSummary | None, CheckRollup | None]:
    """The PR fact for one branch through the repo-pinned client (D11):
    the max-number row of ``gh pr list --head``; checks roll-up for an
    existing PR of any state."""
    rows = rows_of(
        gh.call_json(pr_list_argv(branch), write=False),
        "gh pr list stdout was not a JSON array of objects",
    )
    if not rows:
        return None, None
    best = max(rows, key=lambda row: required_int(row, "number"))
    summary = PrSummary(
        number=required_int(best, "number"),
        state=required_str(best, "state"),
        merge_state_status=optional_str(best, "mergeStateStatus") or "",
    )
    return summary, _rollup(pull_checks(gh, summary.number))


def _registered_mtime(main: Path, name: str) -> datetime | None:
    """The ``<main>/.git/worktrees/<name>/gitdir`` stat — the doctor's
    #2136 liveness input; unreadable evidence is None (never triggers)."""
    admin = main / ".git" / "worktrees" / name / "gitdir"
    try:
        epoch = admin.stat().st_mtime
    except OSError:
        return None
    return datetime.fromtimestamp(epoch, tz=UTC)


def collect(
    main_checkout: Path,
    *,
    parent: Path | None,
    git: SubprocessRunner,
    gh: GhClient,
    proc_root: Path,
    leases_home: Path,
    target_env: Mapping[str, str] | None = None,
) -> list[WorktreeFacts]:
    """Facts for every registered worktree plus every orphan
    ``taskboard-WT-*`` directory under the parent.

    The main checkout itself is not a lane row: the classifier has no
    main class, and the doctor skips the primary checkout first
    (worktree-doctor.sh:204-206) — including it would misreport the
    anchor as a foreign sweep candidate.
    """
    main = main_checkout.resolve()
    resolved_parent = (parent if parent is not None else main.parent).resolve()
    tip = _out(git, ["git", "-C", str(main), "rev-parse", "origin/main"]) or None

    rows = _parse_porcelain(
        git.run(["git", "-C", str(main), "worktree", "list", "--porcelain"]).stdout.decode(
            errors="replace"
        )
    )
    registered_paths = {row.path.resolve() for row in rows}
    cwds = scan_cwds(proc_root)

    facts: list[WorktreeFacts] = []
    for row in rows:
        path = row.path.resolve()
        if path == main:
            continue  # the anchor checkout is not a lane (see docstring)
        facts.append(
            _facts_for(
                path,
                parent=resolved_parent,
                main=main,
                git=git,
                gh=gh,
                tip=tip,
                row=row,
                registered=True,
                cwds=cwds,
                proc_root=proc_root,
                leases_home=leases_home,
                target_env=target_env,
            )
        )
    for orphan in sorted(resolved_parent.glob("taskboard-WT-*")):
        if not orphan.is_dir() or orphan.resolve() in registered_paths:
            continue
        orphan_path = orphan.resolve()
        facts.append(
            WorktreeFacts(
                path=orphan_path,
                name=orphan_path.name,
                registered=False,
                path_under_parent=orphan_path.is_relative_to(resolved_parent),
                flat_named=orphan_path.name.startswith("taskboard-WT-"),
                dir_exists=True,
                cwd_occupied=cwd_occupied(orphan_path, cwds),
            )
        )
    return facts


def _facts_for(
    path: Path,
    *,
    parent: Path,
    main: Path,
    git: SubprocessRunner,
    gh: GhClient,
    tip: str | None,
    row: _RegisteredRow,
    registered: bool,
    cwds: frozenset[Path],
    proc_root: Path,
    leases_home: Path,
    target_env: Mapping[str, str] | None,
) -> WorktreeFacts:
    """Assemble one registered worktree's facts (D1's per-fact table)."""
    branch = row.branch
    head = row.head
    dir_exists = path.is_dir()
    dirty = False
    untracked = 0
    if dir_exists:
        # An unreadable tree is not provably clean (the doctor's SKIP
        # posture, worktree-doctor.sh:215-217): conservative dirty.
        status = git.run(["git", "-C", str(path), "status", "--porcelain"])
        if status.returncode != 0:
            dirty = True
        else:
            lines = status.stdout.decode(errors="replace").splitlines()
            dirty = any(not line.startswith("??") for line in lines)
            untracked = sum(1 for line in lines if line.startswith("??"))
    unique = (
        _git_int(git, ["git", "-C", str(main), "rev-list", "--count", f"origin/main..{head}"])
        if head is not None
        else 0
    )
    contained = contained_in_origin_main(git, main, head) if head is not None else False

    upstream: str | None = None
    ahead = behind = 0
    if branch is not None:
        upstream = (
            _out(
                git,
                [
                    "git",
                    "-C",
                    str(main),
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    f"refs/remotes/origin/{branch}",
                ],
            )
            or None
        )
        if upstream is not None and head is not None:
            counts = _out(
                git,
                [
                    "git",
                    "-C",
                    str(main),
                    "rev-list",
                    "--left-right",
                    "--count",
                    f"origin/{branch}...{head}",
                ],
            )
            parts = counts.split()
            if len(parts) == 2:
                behind, ahead = int(parts[0]), int(parts[1])

    pr: PrSummary | None = None
    checks: CheckRollup | None = None
    lease_live = False
    target: TargetDirFacts | None = None
    if branch is not None and branch != "main" and not row.detached:
        # The helper refuses main by design (target-dir-for-branch.sh:121),
        # so the helper-backed facts are read only for real lane branches.
        pr, checks = collect_pr(branch, gh)
        target = target_dir_facts(main, branch, git, env=target_env)
        lease_live = lease_is_live(lease_path(leases_home, target.slug), proc_root)

    return WorktreeFacts(
        path=path,
        name=path.name,
        registered=registered,
        path_under_parent=path.is_relative_to(parent),
        flat_named=path.name.startswith("taskboard-WT-"),
        branch=branch,
        head=head,
        bare=row.bare,
        detached=row.detached,
        locked=row.locked,
        prunable=row.prunable,
        dir_exists=dir_exists,
        dirty=dirty,
        untracked_count=untracked,
        unique_commits=unique,
        contained=contained,
        at_tip=head is not None and tip is not None and head == tip,
        upstream_sha=upstream,
        ahead=ahead,
        behind=behind,
        pushed=upstream is not None and upstream == head,
        registered_mtime=_registered_mtime(main, path.name),
        pr=pr,
        checks=checks,
        lease_live=lease_live,
        cwd_occupied=cwd_occupied(path, cwds),
        target=target,
    )
