"""The CI run listing read and the pure main-CI verdict (the
2027-01-01 non-strict merge policy, plan
``.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md`` §5.3).

With "require branches to be up to date before merging" OFF and
``Code Coverage`` no longer a required context, the post-merge CI run
on ``main`` is the authority for the integrated result — so ``pr
merge``'s :class:`harness.pr.merge.MainRed` guard reads the workflow's
latest completed ``push`` run on ``main`` before merging. The argv
mirrors the shell verdict script's exact spelling (the ``gh run list``
call in ``scripts/ci-main-last-run-green.sh``) with the repository
slug spliced by construction; the verdict is a pure function over the
parsed rows mirroring the script's ``latest_completed_conclusion``
minus the ``GITHUB_RUN_ID`` exclusion — the harness merges from
outside any run, so there is no run to exclude here.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from datetime import datetime

from harness.config import REPOSITORY_SLUG
from harness.gh.client import (
    GhClient,
    Transport,
    optional_str,
    required_int,
    required_str,
    rows_of,
)

#: The run-list read's field set — the verdict script's exact fields.
_CI_RUNS_FIELDS = "databaseId,status,conclusion"

#: The run-list look-back depth — the verdict script's ``--limit``.
_CI_RUNS_LIMIT = 10

#: The pull-request run-list read's field set and look-back depth
#: (stage-1 chunk-4 plan D2, §4).
_CI_PULL_RUNS_FIELDS = "databaseId,headSha,status,conclusion,createdAt,event,headBranch"
_CI_PULL_RUNS_LIMIT = 20


def ci_pull_runs_argv(branch: str) -> list[str]:
    """The pull-request CI run-list read for one head branch
    (stage-1 chunk-4 plan D2, §4)."""
    return [
        "gh",
        "run",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--workflow",
        "ci.yml",
        "--event",
        "pull_request",
        "--branch",
        branch,
        "--limit",
        str(_CI_PULL_RUNS_LIMIT),
        "--json",
        _CI_PULL_RUNS_FIELDS,
    ]


def ci_main_runs_argv() -> list[str]:
    """The run-list read (the verdict script's argv, repo-pinned)."""
    return [
        "gh",
        "run",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--workflow",
        "ci.yml",
        "--branch",
        "main",
        "--event",
        "push",
        "--limit",
        str(_CI_RUNS_LIMIT),
        "--json",
        _CI_RUNS_FIELDS,
    ]


@dataclass(frozen=True)
class CiRun:
    """One ``gh run list`` row.

    The main-push read populates ``database_id``, ``status`` and
    ``conclusion``; the pull-request read also populates ``head_sha``,
    ``created_at``, ``event`` and ``head_branch``.
    """

    database_id: int
    status: str
    conclusion: str | None = None
    head_sha: str | None = None
    created_at: str | None = None
    event: str | None = None
    head_branch: str | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> CiRun:
        """``databaseId`` and ``status`` required (loud Transport on
        wire drift, D2.15's law); the conclusion and optional pull-run
        fields are lenient — an in-progress run legitimately carries no
        conclusion."""
        return cls(
            database_id=required_int(row, "databaseId"),
            status=required_str(row, "status"),
            conclusion=optional_str(row, "conclusion"),
            head_sha=optional_str(row, "headSha"),
            created_at=optional_str(row, "createdAt"),
            event=optional_str(row, "event"),
            head_branch=optional_str(row, "headBranch"),
        )


def ci_main_push_runs(client: GhClient) -> tuple[CiRun, ...]:
    """The CI workflow's ``push``-event runs on ``main``, at most ten
    newest first. A broken read raises the bounded-retry
    :class:`Transport` — the parkable class, never an empty set (the
    lane-watch law: could-not-check is never conflated with green)."""
    rows = rows_of(
        client.call_json(ci_main_runs_argv(), write=False),
        "gh run list stdout was not a JSON array of objects",
    )
    return tuple(CiRun.from_cli_json(row) for row in rows)


def ci_pull_runs(client: GhClient, branch: str) -> tuple[CiRun, ...]:
    """The CI workflow's ``pull_request``-event runs for ``branch``,
    newest first (stage-1 chunk-4 plan D2).

    ``databaseId``, ``headSha``, ``status``, and an aware ISO
    ``createdAt`` are required on every row — wire drift or a naive
    timestamp raises :class:`Transport`, never an empty list or a
    silent skip.
    """
    rows = rows_of(
        client.call_json(ci_pull_runs_argv(branch), write=False),
        "gh run list stdout was not a JSON array of objects",
    )
    runs: list[CiRun] = []
    for row in rows:
        run = CiRun.from_cli_json(row)
        required_str(row, "headSha")
        created_at = required_str(row, "createdAt")
        try:
            instant = datetime.fromisoformat(created_at)
        except ValueError as error:
            raise Transport(f"gh run row createdAt is not ISO: {error}") from error
        if instant.tzinfo is None:
            raise Transport("gh run row createdAt is naive")
        runs.append(run)
    return tuple(runs)


# --- the pure verdict (the guard's input; no client, no IO) ---


@dataclass(frozen=True)
class MainGreen:
    """The latest completed push run on ``main`` succeeded."""


@dataclass(frozen=True)
class MainFailed:
    """The latest completed push run on ``main`` ended in any
    non-success conclusion (failure, timed_out, cancelled, skipped);
    ``run`` is the deciding run — the detail the human trail names."""

    run: CiRun


@dataclass(frozen=True)
class MainUnknown:
    """No completed push run at all — neither green nor red: the caller
    parks (could-not-check), it never merges blind and never refuses."""

    cause: str


MainCiVerdict = MainGreen | MainFailed | MainUnknown


def main_ci_verdict(runs: tuple[CiRun, ...]) -> MainCiVerdict:
    """The pure verdict over the parsed runs, mirroring
    ``scripts/ci-main-last-run-green.sh``'s ``latest_completed_conclusion``
    without the run exclusion: among rows with ``status == "completed"``
    the highest ``databaseId`` decides; ``success`` is green; any other
    conclusion is red; no completed row at all is unknown. In-progress
    runs are ignored (they are not the authority yet). A listing whose
    rows fail the parser never reaches here — the read raises
    :class:`Transport`, the parkable class, directly."""
    completed = [run for run in runs if run.status == "completed"]
    if not completed:
        return MainUnknown(cause="no completed CI push run on main")
    deciding = max(completed, key=lambda run: run.database_id)
    if deciding.conclusion == "success":
        return MainGreen()
    return MainFailed(run=deciding)
