"""The failure bundle (D9): one call, the whole failure dossier.

Reads: the script's ``status --json`` child (the document — the bundle
uses it whatever the child's exit; ``failedExcerpts`` drive the log
fetches), one ``gh pr view`` for the diffstat triple, base SHA and
commit rows (gh is sanctioned: design §10 — "wraps
``scripts/pr-watch.sh`` or gh"), and per FAIL row whose check URL
matches the Actions run/job shape, ``gh run view --log-failed`` for the
complete log. A link without that shape (SonarCloud, …) yields excerpt
only.

Layout: ``<home>/runs/<run_id>/bundles/bundle-<n>.md`` with the full
logs beside it. The dossier carries the last :data:`LOG_TAIL_LINES`
lines of each log; the complete log is the file beside it. The
redactor runs on every written text.
"""

import re
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, Tooling, Usage
from harness.gh.client import GhClient, Transport, required_int, required_str
from harness.logstore import EventStore
from harness.output import redact
from harness.pr.watch import (
    PrStatus,
    parse_status_document,
    script_child_retrying,
    status_child_argv,
)
from harness.runner import SubprocessRunner

#: The dossier's per-log truncation: the last N lines, never fewer when
#: the log is shorter (D9).
LOG_TAIL_LINES = 400

#: The same run/job pair the script's excerpt path extracts
#: (scripts/pr-watch.sh:129-151); anything else has no fetchable log.
_ACTIONS_LINK = re.compile(r"/actions/runs/(\d+)/job/(\d+)")


@dataclass(frozen=True)
class Diffstat:
    """The PR's changed-file triple."""

    files_changed: int
    additions: int
    deletions: int


@dataclass(frozen=True)
class BundleCommit:
    """One commit row of the dossier."""

    oid: str
    headline: str


@dataclass(frozen=True)
class FailedCheck:
    """One FAIL row: the excerpt, and — when the check carries an
    Actions link — the fetched full log."""

    name: str
    excerpt: str
    run_id: str | None
    job_id: str | None
    full_log_path: Path | None


@dataclass(frozen=True)
class FailureBundle:
    """The one-call failure dossier (D9)."""

    pr: int
    state: str
    merge_state_status: str
    behind: bool
    base_sha: str
    head_sha: str
    diffstat: Diffstat
    commits: tuple[BundleCommit, ...]
    failed: tuple[FailedCheck, ...]
    bundle_path: Path


def _diffstat_argv(number: int) -> list[str]:
    return [
        "gh",
        "pr",
        "view",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        "commits,changedFiles,additions,deletions,baseRefOid",
    ]


def log_fetch_argv(run_id: str, job_id: str) -> list[str]:
    """The full-log fetch argv (D9)."""
    return [
        "gh",
        "run",
        "view",
        run_id,
        "--repo",
        REPOSITORY_SLUG,
        "--job",
        job_id,
        "--log-failed",
    ]


def _slug(name: str) -> str:
    """Lowercase, non-alphanumeric runs collapsed to ``-``, clipped to
    40 chars (D9's log-file spelling)."""
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")[:40]


def _commits_of(view: Mapping[str, object]) -> tuple[BundleCommit, ...]:
    raw = view.get("commits")
    if not isinstance(raw, list):
        raise Transport("gh pr view commits field is not an array")
    commits: list[BundleCommit] = []
    for row in raw:
        if not isinstance(row, dict):
            raise Transport("a commit row is not an object")
        commits.append(
            BundleCommit(
                oid=required_str(row, "oid"), headline=required_str(row, "messageHeadline")
            )
        )
    return tuple(commits)


def _excerpt_of(status: PrStatus, name: str) -> str:
    """The FAIL row's excerpt from the document (the script emits one
    excerpt row per FAIL row; a missing one reads as empty — lenient,
    the excerpt never blocks the dossier)."""
    for row in status.failed_excerpts:
        if row.name == name:
            return row.excerpt
    return ""


def pr_bundle(
    client: GhClient,
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    *,
    home: Path,
    store: EventStore,
    clock: Clock,
    run_id: str | None = None,
) -> FailureBundle:
    """Assemble the dossier under ``<home>/runs/<run_id>/bundles/``.

    ``run_id`` defaults to ``pr-<n>`` (D9's CLI-level default, resolved
    here so the CLI stays thin). ``store``/``clock`` drive the script
    child's after-event (D14); the snapshot read is checked and retried
    (D1/D3.2) through the client's own injected sleeper.
    """
    child = script_child_retrying(
        runner,
        status_child_argv(script, pr),
        subcommand="status",
        store=store,
        clock=clock,
        sleeper=client.sleeper,
    )
    if child.returncode == int(ExitCode.USAGE):
        raise Usage
    if child.returncode not in (0, 1, 2, 3):
        raise Tooling(f"pr-watch.sh status exited {child.returncode}")
    status = parse_status_document(child.stdout)

    view = client.call_json(_diffstat_argv(pr), write=False)
    if not isinstance(view, dict):
        raise Transport("gh pr view stdout was not a JSON object")
    base_sha = required_str(view, "baseRefOid")
    diffstat = Diffstat(
        files_changed=required_int(view, "changedFiles"),
        additions=required_int(view, "additions"),
        deletions=required_int(view, "deletions"),
    )
    commits = _commits_of(view)

    resolved_run = run_id if run_id is not None else f"pr-{pr}"
    bundles_dir = home / "runs" / resolved_run / "bundles"
    index = 1 + len(list(bundles_dir.glob("bundle-*.md")))
    bundles_dir.mkdir(parents=True, exist_ok=True)

    failed: list[FailedCheck] = []
    sections: list[str] = []
    fail_rows = [row for row in status.checks if row.check_class == "FAIL"]
    for idx, row in enumerate(fail_rows, start=1):
        excerpt = _excerpt_of(status, row.name)
        match = _ACTIONS_LINK.search(row.url) if row.url is not None else None
        if match is None:
            failed.append(
                FailedCheck(
                    name=row.name, excerpt=excerpt, run_id=None, job_id=None, full_log_path=None
                )
            )
            sections.append(f"### {row.name}\n\nExcerpt:\n\n{excerpt}\n")
            continue
        run_part, job_part = match.group(1), match.group(2)
        log_result = client.call_raw(log_fetch_argv(run_part, job_part), write=False)
        text = redact(log_result.stdout.decode(errors="replace"))
        full_path = bundles_dir / f"bundle-{index}-log-{idx}-{_slug(row.name)}.log"
        full_path.write_text(text, encoding="utf-8")
        tail = "\n".join(text.splitlines()[-LOG_TAIL_LINES:])
        failed.append(
            FailedCheck(
                name=row.name,
                excerpt=excerpt,
                run_id=run_part,
                job_id=job_part,
                full_log_path=full_path,
            )
        )
        sections.append(
            f"### {row.name} (run {run_part} job {job_part})\n\n"
            f"Excerpt:\n\n{excerpt}\n\n"
            f"Log tail (full log: {full_path.name}):\n\n{tail}\n"
        )

    dossier = (
        f"# PR {pr} failure bundle\n\n"
        f"state: {status.state}\n"
        f"mergeStateStatus: {status.merge_state_status}\n"
        f"behind: {status.behind}\n"
        f"base: {base_sha}\n"
        f"head: {status.head_ref_oid}\n"
        f"diffstat: {diffstat.files_changed} files, +{diffstat.additions} -{diffstat.deletions}\n"
        "\n## Commits\n\n"
        + "".join(f"- {commit.oid} {commit.headline}\n" for commit in commits)
        + "\n## Failed checks\n\n"
        + "\n".join(sections)
    )
    bundle_path = bundles_dir / f"bundle-{index}.md"
    bundle_path.write_text(redact(dossier), encoding="utf-8")
    return FailureBundle(
        pr=pr,
        state=status.state,
        merge_state_status=status.merge_state_status,
        behind=status.behind,
        base_sha=base_sha,
        head_sha=status.head_ref_oid,
        diffstat=diffstat,
        commits=commits,
        failed=tuple(failed),
        bundle_path=bundle_path,
    )
