"""The CLI: argument parsing and rendering, nothing else (the module law).

The verb table is declarative data (D4): each :class:`VerbSpec` carries
its parser-construction flags/positionals and the handler wiring over
the injected seams; the domain handlers live in :mod:`harness.config`,
:mod:`harness.logstore` and :mod:`harness.gh`. This module never
imports a subprocess — the AST scan in ``tests/test_cli.py`` pins that
line as a fact.
"""

import argparse
import dataclasses
import json
import os
import sqlite3
import sys
from collections.abc import Callable, Mapping, Sequence
from contextlib import closing
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path
from typing import NoReturn

from harness.cache.status import (
    CACHE_HEADERS,
    TargetDirRow,
    cache_prune_apply,
    cache_row_document,
    cache_table_rows,
    collect_cache_status,
)
from harness.clock import Clock, SystemClock
from harness.commitlint.lint import (
    BadType,
    CommitViolation,
    CommitWarning,
    DuplicateSubject,
    EmptyScope,
    MissingScope,
    MissingSpdx,
    SubjectTooLong,
    UnsafeRootMissing,
    lint_commit_message,
)
from harness.commitlint.range import RangeFindings, lint_range
from harness.config import (
    DEFAULT_MAX_PARALLEL,
    DOCTOR_SCRATCH_DIR,
    MAX_LIVE_SESSIONS,
    MILESTONE_ORDER,
    STATUS_WATCH_SECONDS,
    TARGET_ROOT,
    WORKTREE_GRACE_HOURS,
    harness_home,
    issues_db_path,
    script_path,
    version_info,
)
from harness.config import (
    main_checkout as config_main_checkout,
)
from harness.dispatch import ledger as dispatch_ledger
from harness.dispatch.agents import OpencodeRunner, PopenSpawner
from harness.dispatch.ledger import TERMINAL_STATES, RunState
from harness.dispatch.orchestrator import (
    DispatchOutcome,
    RunSpec,
    Verdict,
    abort_run,
    dispatch_status,
    finish_run,
    resume_run,
    run_dispatch,
)
from harness.dispatch.orchestrator import (
    Seams as OrchestratorSeams,
)
from harness.dispatch.report_block import (
    ReportBlockError,
    StageReport,
    parse_stage_report,
)
from harness.dispatch.scheduler import (
    PopenRunSpawner,
    SchedulerOutcome,
    SchedulerSeams,
    run_ready_chunks,
)
from harness.dispatch.usage import aggregate_usage, usage_rows
from harness.enforce import (
    HOOK_DENY_EXIT,
    Denied,
    PayloadError,
    decide,
    parse_payload,
)
from harness.errors import ExitCode, HarnessError, Refused, Tooling, Usage, exit_code_for
from harness.gates.status import GateStatus, gates_status
from harness.gh.client import GhClient
from harness.gh.issues import (
    LINK_KINDS,
    Appended,
    Issue,
    Recorded,
    issue_create,
    issue_flaky_record,
    issue_get,
    issues_labels_scan,
)
from harness.gh.labels import validate_labels
from harness.gh.milestones import (
    Milestone,
    issue_milestone_set,
    milestone_close,
    milestone_create,
    milestone_edit,
    milestone_list,
)
from harness.git.stack import RebaseOutcome, rebase_stack
from harness.issues import due as issues_due
from harness.issues import outbox as issues_outbox
from harness.issues import rank as issues_rank
from harness.issues import store as issues_store
from harness.issues import sync as issues_sync
from harness.issues.store import NotCached, StoredIssue
from harness.llm.probe import ProbeRow, probe
from harness.llm.providers import (
    default_model,
    load_provider_config,
    make_client,
    real_poster,
)
from harness.llm.structured import Rejected
from harness.logstore import (
    Event,
    EventKind,
    EventStore,
    append,
    event_document,
    make_event,
    show_events,
    tail_events,
)
from harness.output import (
    colour_enabled,
    error_document,
    render_json,
    render_table,
)
from harness.planning.propose import plan_propose
from harness.pr.bundle import pr_bundle
from harness.pr.merge import pr_merge
from harness.pr.merge_watch import (
    WATCH_INTERVAL_SECONDS,
    WATCH_TIMEOUT_SECONDS,
    pr_watch_merge,
)
from harness.pr.open import pr_open
from harness.pr.watch import (
    WAIT_INTERVAL_SECONDS,
    WAIT_TIMEOUT_MINUTES,
    BehindOrDirty,
    Failing,
    Green,
    PendingTimeout,
    PrClosed,
    PrStatus,
    StatusCounts,
    pr_rebase,
    pr_status,
    pr_wait,
)
from harness.prompts.assemble import build_prompt
from harness.prompts.dispatch_plan import ParsedDispatchPlan, parse_dispatch_plan
from harness.queue.abort import abort_queue_batch
from harness.queue.add import (
    ADD_HEADERS as QUEUE_ADD_HEADERS,
)
from harness.queue.add import (
    add_document as queue_add_document,
)
from harness.queue.add import (
    add_rows as queue_add_rows,
)
from harness.queue.add import (
    queue_add,
)
from harness.queue.report import QUEUE_STATUS_HEADERS, queue_status_rows, status_document
from harness.queue.rows import EntryState
from harness.queue.runner import RUN_HEADERS, run_queue, run_rows
from harness.queue.seams import QueueSeams
from harness.queue.store import (
    batch_in_flight as queue_batch_in_flight,
)
from harness.queue.store import (
    ejected_entries as queue_ejected_entries,
)
from harness.queue.store import (
    members_of as queue_members_of,
)
from harness.queue.store import (
    waiting_entries as queue_waiting_entries,
)
from harness.runner import RealRunner, RunResult, SubprocessRunner
from harness.sleep import Sleeper, SystemSleeper
from harness.status import (
    QueueBatchStatus,
    QueueStatusSection,
    compose_status_document,
    milestone_progress,
    status_summary_rows,
)
from harness.worktrees.collect import WorktreeFacts, collect
from harness.worktrees.doctor import check as doctor_check
from harness.worktrees.lifecycle import (
    AlreadyWarm,
    GateTimeout,
    Warmed,
    create,
    prewarm,
    teardown,
)
from harness.worktrees.status import (
    PRUNE_HEADERS,
    STATUS_HEADERS,
    WorktreeClass,
    classify,
    prune_table_rows,
    status_row_document,
    status_table_rows,
    watch,
)

#: The dispatch orchestrator's production proc seams (D7/D8): the
#: real meminfo and the real proc tree. Tests inject their own paths.
DISPATCH_MEMINFO_PATH = Path("/proc/meminfo")
DISPATCH_PROC_ROOT = Path("/proc")

#: ``harness log tail``'s default depth, overridable with ``--count``.
TAIL_DEFAULT_COUNT = 20

#: ``harness plan propose``'s default dossier depth (D16).
PROPOSE_TOP_DEFAULT = 15


@dataclass(frozen=True)
class Seams:
    """The seams ``main`` wires: the runner, the environment, the TTY,
    the clock and the sleeper (D2.10 — defaulted so chunk-1 keyword
    constructions keep working). ``main_checkout`` is the chunk-4
    injection for the worktree/cache/gates verbs: production leaves it
    unset (config.py resolves the checkout the runner sits in); the
    fixture tests anchor every path without touching a real worktree."""

    runner: SubprocessRunner
    env: Mapping[str, str]
    isatty: bool
    clock: Clock = field(default_factory=SystemClock)
    sleeper: Sleeper = field(default_factory=SystemSleeper)
    main_checkout: Path | None = None
    doctor_scratch_dir: Path | None = None


@dataclass(frozen=True)
class VerbOutput:
    """What a verb renders: its JSON payload, its human table, and the
    contract exit code (check verbs carry 0/1; action verbs the
    default 0). ``extra_tables`` carries the prune verbs' second table
    (D20's before/after rendering); the human emitter stacks them.
    ``raw_text``, when set, is written verbatim in human mode instead of
    a table (recorded D16 deviation: ``prompt build``'s deliverable is
    the raw stage prompt on stdout, design §5)."""

    json_payload: Mapping[str, object]
    headers: tuple[str, ...]
    rows: tuple[tuple[str, ...], ...]
    exit_code: int = int(ExitCode.OK)
    extra_tables: tuple[tuple[tuple[str, ...], tuple[tuple[str, ...], ...]], ...] = ()
    raw_text: str | None = None


@dataclass(frozen=True)
class FlagSpec:
    """One verb flag's parser-construction data."""

    name: str
    dest: str
    default: object = None
    type: type[str] | type[int] = str
    action: str | None = None  # "append" / "store_true"


@dataclass(frozen=True)
class PositionalSpec:
    """One verb positional's parser-construction data (D2.10)."""

    name: str
    type: type[str] | type[int] = str
    optional: bool = False  # nargs="?", default None
    remainder: bool = False  # nargs=argparse.REMAINDER (D14; no behaviour when False)


@dataclass(frozen=True)
class VerbSpec:
    """One verb of the surface: its key, schema, flags, positionals and
    wiring."""

    noun: str
    verb: str  # "" for the noun-less ``harness version``
    schema: str
    flags: tuple[FlagSpec, ...]
    run: Callable[[Seams, Mapping[str, object]], VerbOutput]
    positionals: tuple[PositionalSpec, ...] = ()


def _run_version(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    info = version_info(seams.runner, seams.env)
    return VerbOutput(
        json_payload={
            "version": info.version,
            "repository": info.repository_slug,
            "main_checkout": str(info.main_checkout),
            "harness_home": str(info.harness_home),
        },
        headers=("field", "value"),
        rows=(
            ("version", info.version),
            ("repository", info.repository_slug),
            ("main-checkout", str(info.main_checkout)),
            ("harness-home", str(info.harness_home)),
        ),
    )


def _log_output(events: list[Event]) -> VerbOutput:
    return VerbOutput(
        json_payload={
            "count": len(events),
            "events": [event_document(event) for event in events],
        },
        headers=("ts", "kind", "actor", "id"),
        rows=tuple((event.ts, event.kind.value, event.actor, event.event_id) for event in events),
    )


def _run_log_show(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    run = flags.get("run")
    run_id = run if isinstance(run, str) else None
    events = show_events(harness_home(seams.env), run_id=run_id)
    output = _log_output(events)
    return VerbOutput(
        json_payload={"run": run_id, **dict(output.json_payload)},
        headers=output.headers,
        rows=output.rows,
    )


def _run_log_tail(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    count = flags.get("count")
    if not isinstance(count, int):
        raise Usage
    output = _log_output(tail_events(harness_home(seams.env), count))
    return VerbOutput(
        json_payload=output.json_payload,
        headers=output.headers,
        rows=output.rows,
    )


_RUN_FLAG = FlagSpec(name="--run", dest="run")
_COUNT_FLAG = FlagSpec(name="--count", dest="count", default=TAIL_DEFAULT_COUNT, type=int)


# --- commit verb wiring (design §11, D14): the pure lints over the
# --- seams' runner; the CLI parses flags and renders findings only. ---


def _finding_document(
    finding: CommitViolation | CommitWarning, commit: str | None
) -> dict[str, object]:
    """One typed document per finding: ``kind`` plus every dataclass
    field; range-mode findings from a commit additionally carry the
    commit's sha."""
    document: dict[str, object] = {"kind": type(finding).__name__}
    document.update(dataclasses.asdict(finding))
    if commit is not None:
        document["commit"] = commit
    return document


def _finding_detail(finding: CommitViolation | CommitWarning) -> str:
    """The human table's detail cell: the fields a human acts on."""
    match finding:
        case BadType(type=token) | MissingScope(type=token) | EmptyScope(type=token):
            return token
        case MissingSpdx(crate=crate, tier=tier):
            return f"{crate} ({tier})"
        case UnsafeRootMissing(crate=crate):
            return crate
        case SubjectTooLong(length=length):
            return str(length)
        case DuplicateSubject(commits=commits):
            return f"{len(commits)} commits"
        case _:
            return ""


def _run_commit_lint(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    message_file = _optional_str(flags, "message_file")
    range_spec = _optional_str(flags, "range")
    if (message_file is None) == (range_spec is None):
        # Exactly one mode is required (D10).
        raise Usage
    if range_spec is not None:
        return _commit_range_output(lint_range(seams.runner, range_spec))
    findings = lint_commit_message(_required_file_text(flags, "message_file"))
    return VerbOutput(
        json_payload={
            "violations": [_finding_document(v, None) for v in findings.violations],
            "warnings": [_finding_document(w, None) for w in findings.warnings],
        },
        headers=("channel", "kind", "detail"),
        rows=tuple(
            [("violation", type(v).__name__, _finding_detail(v)) for v in findings.violations]
            + [("warning", type(w).__name__, _finding_detail(w)) for w in findings.warnings]
        ),
        # Warnings never change the exit code (design §11).
        exit_code=int(ExitCode.RED) if findings.violations else int(ExitCode.OK),
    )


def _commit_range_output(findings: RangeFindings) -> VerbOutput:
    violations: list[dict[str, object]] = []
    warnings: list[dict[str, object]] = []
    rows: list[tuple[str, ...]] = []
    for commit in findings.commits:
        for violation in commit.violations:
            violations.append(_finding_document(violation, commit=commit.sha))
            rows.append(
                ("violation", commit.sha, type(violation).__name__, _finding_detail(violation))
            )
        for warning in commit.warnings:
            warnings.append(_finding_document(warning, commit=commit.sha))
            rows.append(("warning", commit.sha, type(warning).__name__, _finding_detail(warning)))
    for duplicate in findings.duplicates:
        # Range-scoped: no single commit to name.
        violations.append(_finding_document(duplicate, commit=None))
        rows.append(("violation", "", type(duplicate).__name__, _finding_detail(duplicate)))
    return VerbOutput(
        json_payload={"violations": violations, "warnings": warnings},
        headers=("channel", "commit", "kind", "detail"),
        rows=tuple(rows),
        exit_code=int(ExitCode.RED) if violations else int(ExitCode.OK),
    )


def _remainder_paths(flags: Mapping[str, object]) -> tuple[str, ...]:
    """The paths after ``--`` (D11): one leading literal ``--`` token is
    stripped, because REMAINDER's ``--`` handling differs across the
    3.12 floor and the 3.14 dev interpreter. Only the first leading
    token, so a path named ``--`` is never silently dropped."""
    value = flags.get("paths")
    if not isinstance(value, list):
        return ()
    paths = [item for item in value if isinstance(item, str)]
    if paths and paths[0] == "--":
        paths = paths[1:]
    return tuple(paths)


def _run_child(runner: SubprocessRunner, argv: list[str]) -> RunResult:
    """One git child; an unstartable binary is :class:`Tooling` (the
    runner never raises for a nonzero child itself)."""
    try:
        return runner.run(argv)
    except OSError as error:
        raise Tooling("git could not run") from error


def _git_refusal(stage: str, returncode: int) -> VerbOutput:
    return VerbOutput(
        json_payload={"committed": False, "stage": stage, "returncode": returncode},
        headers=("committed", "stage", "kind", "detail"),
        rows=(("no", stage, str(returncode), ""),),
        exit_code=int(ExitCode.REFUSED),
    )


def _run_commit_make(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """Lint, ``git add -- <paths>`` (explicit paths; ``--all`` is the
    only bulk spelling), then ``git commit -F <file>`` with the git
    hooks ON — no argv this verb builds skips or suppresses a hook
    (design §11, D11; the recording-runner test in
    ``tests/test_cli_commit.py`` is the machine oracle). Order is
    refusal-safe: a lint failure leaves git untouched."""
    use_all = flags.get("all") is True
    paths = _remainder_paths(flags)
    if use_all and paths:
        raise Usage
    if not use_all and not paths:
        raise Usage
    message_path = _required_str(flags, "message_file")
    findings = lint_commit_message(_file_text(message_path))
    if findings.violations:
        return VerbOutput(
            json_payload={
                "committed": False,
                "violations": [_finding_document(v, None) for v in findings.violations],
                "warnings": [_finding_document(w, None) for w in findings.warnings],
            },
            headers=("committed", "stage", "kind", "detail"),
            rows=tuple(
                ("no", "lint", type(v).__name__, _finding_detail(v)) for v in findings.violations
            ),
            exit_code=int(ExitCode.REFUSED),
        )
    add_argv = ["git", "add", "--all"] if use_all else ["git", "add", "--", *paths]
    if (add_result := _run_child(seams.runner, add_argv)).returncode != 0:
        return _git_refusal("git-add", add_result.returncode)
    commit_argv = ["git", "commit", "-F", message_path]
    if (commit_result := _run_child(seams.runner, commit_argv)).returncode != 0:
        return _git_refusal("git-commit", commit_result.returncode)
    return VerbOutput(
        json_payload={"committed": True},
        headers=("committed",),
        rows=(("yes",),),
    )


# --- gh verb wiring (D2.10): construct the client from the seams, call
# --- the library verb, map the typed result to a VerbOutput. ---


def _gh_client(seams: Seams) -> GhClient:
    return GhClient(
        runner=seams.runner,
        clock=seams.clock,
        sleeper=seams.sleeper,
        store=EventStore(home=harness_home(seams.env)),
    )


def _store(seams: Seams) -> sqlite3.Connection:
    """The per-verb store connection: opened migrated, closed by the
    handler's ``closing`` block (D3.1's connections are per-verb)."""
    conn = issues_store.connect(issues_db_path(seams.env))
    issues_store.migrate(conn)
    return conn


def _now_instant(seams: Seams, flags: Mapping[str, object]) -> datetime:
    """The verb's instant: the injected clock, or the parsed ``--now``
    (for tests and reports — design §8); naive input reads as UTC,
    unparsable input is usage (exit 4)."""
    raw = _optional_str(flags, "now")
    if raw is None:
        return seams.clock.now()
    try:
        instant = datetime.fromisoformat(raw)
    except ValueError as error:
        raise Usage from error
    if instant.tzinfo is None:
        return instant.replace(tzinfo=UTC)
    return instant


def _required_str(flags: Mapping[str, object], key: str) -> str:
    value = flags.get(key)
    if isinstance(value, str) and value:
        return value
    raise Usage


def _required_int(flags: Mapping[str, object], key: str) -> int:
    value = flags.get(key)
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Usage


def _optional_str(flags: Mapping[str, object], key: str) -> str | None:
    value = flags.get(key)
    return value if isinstance(value, str) else None


def _optional_int(flags: Mapping[str, object], key: str) -> int | None:
    value = flags.get(key)
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def _needs_rows(flags: Mapping[str, object]) -> tuple[str, ...]:
    """The repeatable ``--needs <n>=<a,b,c>`` rows (D2), in argv order."""
    value = flags.get("needs")
    if isinstance(value, list):
        return tuple(item for item in value if isinstance(item, str))
    return ()


def _label_values(flags: Mapping[str, object]) -> tuple[str, ...]:
    value = flags.get("label")
    if isinstance(value, list):
        return tuple(item for item in value if isinstance(item, str))
    return ()


def _file_text(path_value: str) -> str:
    """Bodies come from files, never inline strings (design §7)."""
    try:
        return Path(path_value).read_text(encoding="utf-8")
    except OSError as error:
        raise Usage from error


def _required_file_text(flags: Mapping[str, object], key: str) -> str:
    return _file_text(_required_str(flags, key))


def _issue_document(issue: Issue) -> dict[str, object]:
    return {
        "number": issue.number,
        "title": issue.title,
        "state": issue.state,
        "created_at": issue.created_at,
        "updated_at": issue.updated_at,
        "closed_at": issue.closed_at,
        "labels": list(issue.labels),
        "milestone": issue.milestone,
        "body": issue.body,
        "state_reason": issue.state_reason,
        "url": issue.url,
    }


def _milestone_document(milestone: Milestone) -> dict[str, object]:
    return {
        "number": milestone.number,
        "title": milestone.title,
        "description": milestone.description,
        "state": milestone.state,
        "due_on": milestone.due_on,
        "open_issues": milestone.open_issues,
        "closed_issues": milestone.closed_issues,
    }


def _stored_issue_document(issue: StoredIssue) -> dict[str, object]:
    """The cached row's document: exactly what the store caches, plus
    nothing (GitHub stays authoritative — P6)."""
    return {
        "number": issue.number,
        "title": issue.title,
        "state": issue.state,
        "created_at": issue.created_at,
        "updated_at": issue.updated_at,
        "closed_at": issue.closed_at,
        "labels": list(issue.labels),
        "milestone": issue.milestone,
        "body": issue.body,
    }


def _run_issue_search(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """Cache-aware search (design §8): the store is read, ``gh`` is not
    called; an empty result is data, not a failure."""
    query = _required_str(flags, "query")
    limit_value = flags.get("limit")
    limit = limit_value if isinstance(limit_value, int) else 30
    with closing(_store(seams)) as conn:
        rows = issues_store.search_issues(conn, query, limit=limit)
    fetched_at = max((row.fetched_at for row in rows), default=None)
    return VerbOutput(
        json_payload={
            "count": len(rows),
            "fetched_at": fetched_at,
            "issues": [_stored_issue_document(row) for row in rows],
        },
        headers=("number", "title", "state"),
        rows=tuple((str(row.number), row.title, row.state) for row in rows),
    )


def _run_issue_show(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """Cache-aware show; ``--refresh`` runs a sync first (design §8's
    literal wording). A missing row is typed NotCached (exit 3)."""
    number = _required_int(flags, "number")
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        if flags.get("refresh") is True:
            issues_sync.sync(client, conn, seams.clock)
        stored = issues_store.get_issue(conn, number)
    if stored is None:
        raise NotCached(f"issue {number} is not cached; run issue sync or --refresh first")
    return VerbOutput(
        json_payload={
            "issue": _stored_issue_document(stored),
            "fetched_at": stored.fetched_at,
        },
        headers=("field", "value"),
        rows=(
            ("number", str(stored.number)),
            ("title", stored.title),
            ("state", stored.state),
            ("labels", ",".join(stored.labels)),
            ("milestone", stored.milestone or ""),
            ("fetched-at", stored.fetched_at),
        ),
    )


def _run_issue_sync(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The sync verb: full dump, then incremental (design §8)."""
    since = _optional_str(flags, "since")
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        report = issues_sync.sync(client, conn, seams.clock, since=since)
    return VerbOutput(
        json_payload={
            "mode": report.mode,
            "upserted": report.upserted,
            "cursor_before": report.cursor_before,
            "cursor_after": report.cursor_after,
            "fetched_at": report.fetched_at,
        },
        headers=("mode", "upserted", "cursor"),
        rows=((report.mode, str(report.upserted), report.cursor_after or ""),),
    )


def _rank_rows(conn: sqlite3.Connection) -> tuple[issues_rank.RankRow, ...]:
    """The rank input: every cached row (rank filters closed itself)."""
    return tuple(
        issues_rank.RankRow(
            number=stored.number,
            title=stored.title,
            state=stored.state,
            labels=stored.labels,
            milestone=stored.milestone,
            created_at=stored.created_at or "",
            next_look_at=next_look_at,
            fetched_at=stored.fetched_at,
        )
        for stored, next_look_at in issues_store.open_issues_with_look(conn)
    )


def _rank_entry_document(entry: issues_rank.RankEntry) -> dict[str, object]:
    return {
        "number": entry.number,
        "title": entry.title,
        "tier": entry.tier,
        "milestone": entry.milestone,
        "priority": entry.priority,
        "effort": entry.effort,
        "created_at": entry.created_at,
        "due": entry.due,
        "fetched_at": entry.fetched_at,
    }


def _run_issue_rank(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    now = _now_instant(seams, flags)
    top_value = flags.get("top")
    top = top_value if isinstance(top_value, int) and not isinstance(top_value, bool) else None
    with closing(_store(seams)) as conn:
        entries = issues_rank.rank(_rank_rows(conn), now=now, milestone_order=MILESTONE_ORDER)
    if top is not None:
        entries = entries[:top]
    return VerbOutput(
        json_payload={
            "count": len(entries),
            "now": now.isoformat(),
            "entries": [_rank_entry_document(entry) for entry in entries],
        },
        headers=("number", "tier", "milestone", "priority", "effort"),
        rows=tuple(
            (
                str(entry.number),
                entry.tier,
                entry.milestone or "",
                entry.priority or "",
                entry.effort or "",
            )
            for entry in entries
        ),
    )


def _run_issue_due(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    now = _now_instant(seams, flags)
    with closing(_store(seams)) as conn:
        entries = issues_due.due_rows(conn, now=now)
    documents = [
        {
            "number": entry.number,
            "title": entry.title,
            "reason": entry.reason,
            "next_look_at": entry.next_look_at,
            "fetched_at": entry.fetched_at,
        }
        for entry in entries
    ]
    return VerbOutput(
        json_payload={"count": len(entries), "now": now.isoformat(), "entries": documents},
        headers=("number", "reason"),
        rows=tuple((str(entry.number), entry.reason) for entry in entries),
    )


def _enrichment_document(enrichment: issues_store.Enrichment) -> dict[str, object]:
    return {
        "number": enrichment.number,
        "next_look_at": enrichment.next_look_at,
        "upstream_last_checked_at": enrichment.upstream_last_checked_at,
        "upstream_note": enrichment.upstream_note,
    }


def _run_issue_snooze(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    number = _required_int(flags, "number")
    until = _required_str(flags, "until")
    reason = _optional_str(flags, "reason")
    with closing(_store(seams)) as conn:
        enrichment = issues_due.snooze(conn, number, until=until, reason=reason, clock=seams.clock)
    return VerbOutput(
        json_payload={"enrichment": _enrichment_document(enrichment)},
        headers=("number", "next-look-at"),
        rows=((str(enrichment.number), enrichment.next_look_at or ""),),
    )


def _run_issue_look(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    number = _required_int(flags, "number")
    found = _optional_str(flags, "found")
    until = _optional_str(flags, "until")
    with closing(_store(seams)) as conn:
        enrichment = issues_due.look(conn, number, found=found, until=until, clock=seams.clock)
    return VerbOutput(
        json_payload={"enrichment": _enrichment_document(enrichment)},
        headers=("number", "next-look-at"),
        rows=((str(enrichment.number), enrichment.next_look_at or ""),),
    )


def _outbox_entry_document(entry: issues_outbox.OutboxEntry) -> dict[str, object]:
    return {
        "id": entry.id,
        "verb": entry.verb,
        "state": entry.state,
        "attempts": entry.attempts,
        "created_at": entry.created_at,
        "sent_at": entry.sent_at,
        "last_error": entry.last_error,
    }


def _run_issue_outbox_list(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    with closing(_store(seams)) as conn:
        entries = issues_outbox.list_entries(conn)
    return VerbOutput(
        json_payload={
            "count": len(entries),
            "entries": [_outbox_entry_document(entry) for entry in entries],
        },
        headers=("id", "verb", "state", "attempts"),
        rows=tuple(
            (str(entry.id), entry.verb, entry.state, str(entry.attempts)) for entry in entries
        ),
    )


def _run_issue_outbox_retry(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        report = issues_outbox.retry(client, conn, seams.clock)
    return VerbOutput(
        json_payload={
            "resolved": report.resolved,
            "failed": report.failed,
            "outcomes": [
                {"outbox_id": outcome.outbox_id, "verb": outcome.verb, "sent": outcome.sent}
                for outcome in report.outcomes
            ],
        },
        headers=("id", "verb", "sent"),
        rows=tuple(
            (str(outcome.outbox_id), outcome.verb, str(outcome.sent)) for outcome in report.outcomes
        ),
        exit_code=int(ExitCode.OK) if report.failed == 0 else int(ExitCode.TOOLING),
    )


def _validate_issue_labels(issue: Issue) -> list[dict[str, object]]:
    """One typed document per violation of the issue's label set."""
    documents: list[dict[str, object]] = []
    for violation in validate_labels(issue.labels):
        document: dict[str, object] = {"kind": type(violation).__name__}
        document.update(dataclasses.asdict(violation))
        documents.append(document)
    return documents


def _run_labels_check(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    number = flags.get("number")
    check_all = flags.get("all") is True
    client = _gh_client(seams)
    if check_all:
        issues = issues_labels_scan(client)
    elif isinstance(number, int):
        issues = (issue_get(client, number),)
    else:
        raise Usage
    checked = 0
    violations: list[dict[str, object]] = []
    rows: list[tuple[str, ...]] = []
    for issue in issues:
        checked += 1
        findings = _validate_issue_labels(issue)
        if findings:
            violations.append({"number": issue.number, "violations": findings})
            rows.extend((str(issue.number), str(f["kind"])) for f in findings)
        else:
            rows.append((str(issue.number), "ok"))
    return VerbOutput(
        json_payload={"checked": checked, "violations": violations},
        headers=("number", "violation"),
        rows=tuple(rows),
        exit_code=int(ExitCode.RED) if violations else int(ExitCode.OK),
    )


def _run_issue_create(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    ref = issue_create(
        _gh_client(seams),
        title=_required_str(flags, "title"),
        body=_required_file_text(flags, "body_file"),
        labels=_label_values(flags),
        confirm_not_duplicate=flags.get("confirm_not_duplicate") is True,
    )
    return VerbOutput(
        json_payload={"number": ref.number, "url": ref.url},
        headers=("number", "url"),
        rows=((str(ref.number), ref.url or ""),),
    )


def _run_issue_close(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        ref = issues_store.close_cached(
            client,
            conn,
            _required_int(flags, "number"),
            _required_file_text(flags, "evidence_file"),
            clock=seams.clock,
        )
    return VerbOutput(
        json_payload={"comment_id": ref.id, "url": ref.url},
        headers=("comment-id", "url"),
        rows=((str(ref.id), ref.url or ""),),
    )


def _run_issue_reopen(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        ref = issues_store.reopen_cached(
            client,
            conn,
            _required_int(flags, "number"),
            _required_str(flags, "new_information"),
            clock=seams.clock,
        )
    return VerbOutput(
        json_payload={"comment_id": ref.id, "url": ref.url},
        headers=("comment-id", "url"),
        rows=((str(ref.id), ref.url or ""),),
    )


def _run_issue_comment(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        ref = issues_store.comment_cached(
            client,
            conn,
            _required_int(flags, "number"),
            _required_file_text(flags, "body_file"),
            clock=seams.clock,
        )
    return VerbOutput(
        json_payload={"comment_id": ref.id, "url": ref.url},
        headers=("comment-id", "url"),
        rows=((str(ref.id), ref.url or ""),),
    )


def _run_issue_edit(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    title = _optional_str(flags, "title")
    body_file = _optional_str(flags, "body_file")
    if title is None and body_file is None:
        raise Usage
    body = None if body_file is None else _required_file_text(flags, "body_file")
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        issue = issues_store.edit_cached(
            client,
            conn,
            _required_int(flags, "number"),
            title=title,
            body=body,
            clock=seams.clock,
        )
    return VerbOutput(
        json_payload={"issue": _issue_document(issue)},
        headers=("number", "title"),
        rows=((str(issue.number), issue.title),),
    )


def _run_label_add(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        labels = issues_store.label_add_cached(
            client, conn, _required_int(flags, "number"), _label_values(flags), clock=seams.clock
        )
    return VerbOutput(
        json_payload={"labels": [label.name for label in labels]},
        headers=("label",),
        rows=tuple((label.name,) for label in labels),
    )


def _run_label_remove(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        labels = issues_store.label_remove_cached(
            client, conn, _required_int(flags, "number"), _label_values(flags), clock=seams.clock
        )
    return VerbOutput(
        json_payload={"labels": [label.name for label in labels]},
        headers=("label",),
        rows=tuple((label.name,) for label in labels),
    )


def _run_label_set(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        labels = issues_store.label_set_cached(
            client, conn, _required_int(flags, "number"), _label_values(flags), clock=seams.clock
        )
    return VerbOutput(
        json_payload={"labels": [label.name for label in labels]},
        headers=("label",),
        rows=tuple((label.name,) for label in labels),
    )


def _run_issue_link(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    kind = _required_str(flags, "kind")
    if kind not in LINK_KINDS:
        raise Usage
    client = _gh_client(seams)
    with closing(_store(seams)) as conn:
        ref = issues_store.link_cached(
            client,
            conn,
            _required_int(flags, "a"),
            _required_int(flags, "b"),
            kind=kind,
            clock=seams.clock,
        )
    return VerbOutput(
        json_payload={"comment_id": ref.id, "url": ref.url},
        headers=("comment-id", "url"),
        rows=((str(ref.id), ref.url or ""),),
    )


def _flaky_outcome_document(outcome: Appended | Recorded) -> dict[str, object]:
    """D18's payload: the union's receipt fields under one shape (the
    create path's comment id is None)."""
    if isinstance(outcome, Appended):
        return {
            "outcome": type(outcome).__name__,
            "issue": outcome.issue,
            "comment_id": outcome.comment.id,
            "url": outcome.comment.url,
            "title": outcome.title,
        }
    return {
        "outcome": type(outcome).__name__,
        "issue": outcome.issue.number,
        "comment_id": None,
        "url": outcome.issue.url,
        "title": outcome.title,
    }


def _run_issue_flaky_record(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """Search first, then append or record (D18). ``--test`` and the
    observation file are CLI-required (zero gh calls on a miss);
    ``--binary``/``--context`` are create-path requirements the library
    checks after the search."""
    outcome = issue_flaky_record(
        _gh_client(seams),
        test=_required_str(flags, "test"),
        observation=_required_file_text(flags, "observation_file"),
        binary=_optional_str(flags, "binary"),
        context=_optional_str(flags, "context"),
    )
    if isinstance(outcome, Appended):
        rows: tuple[tuple[str, ...], ...] = (
            (type(outcome).__name__, str(outcome.issue), str(outcome.comment.id)),
        )
    else:
        rows = ((type(outcome).__name__, str(outcome.issue.number), "-"),)
    return VerbOutput(
        json_payload=_flaky_outcome_document(outcome),
        headers=("outcome", "issue", "comment-id"),
        rows=rows,
    )


def _run_issue_milestone_set(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    milestone_name = _required_str(flags, "milestone")
    number = _required_int(flags, "number")
    resolved: str | None = None if milestone_name == "none" else milestone_name
    issue_milestone_set(_gh_client(seams), number, resolved)
    return VerbOutput(
        json_payload={"issue": number, "milestone": resolved},
        headers=("issue", "milestone"),
        rows=((str(number), resolved or "cleared"),),
    )


def _run_milestone_list(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    state = _optional_str(flags, "state") or "open"
    milestones = milestone_list(_gh_client(seams), state=state)
    return VerbOutput(
        json_payload={
            "count": len(milestones),
            "milestones": [_milestone_document(m) for m in milestones],
        },
        headers=("number", "title", "state", "open", "closed"),
        rows=tuple(
            (str(m.number), m.title, m.state, str(m.open_issues), str(m.closed_issues))
            for m in milestones
        ),
    )


def _run_milestone_create(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    milestone = milestone_create(
        _gh_client(seams),
        _required_str(flags, "title"),
        description=_optional_str(flags, "description"),
        due_on=_optional_str(flags, "due_on"),
    )
    return VerbOutput(
        json_payload={"milestone": _milestone_document(milestone)},
        headers=("number", "title", "state"),
        rows=((str(milestone.number), milestone.title, milestone.state),),
    )


def _run_milestone_edit(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    title = _optional_str(flags, "title")
    description = _optional_str(flags, "description")
    due_on = _optional_str(flags, "due_on")
    if title is None and description is None and due_on is None:
        raise Usage
    milestone = milestone_edit(
        _gh_client(seams),
        _required_int(flags, "number"),
        title=title,
        description=description,
        due_on=due_on,
    )
    return VerbOutput(
        json_payload={"milestone": _milestone_document(milestone)},
        headers=("number", "title", "state"),
        rows=((str(milestone.number), milestone.title, milestone.state),),
    )


def _run_milestone_close(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    milestone = milestone_close(_gh_client(seams), _required_int(flags, "number"))
    return VerbOutput(
        json_payload={"milestone": _milestone_document(milestone)},
        headers=("number", "title", "state"),
        rows=((str(milestone.number), milestone.title, milestone.state),),
    )


# --- chunk-7 verb wiring (D16): the handlers construct clients only
# --- through the llm.providers / prompts / planning / dispatch seams,
# --- so cli.py never imports a backend module or a subprocess. ---


def _probe_row_document(row: ProbeRow) -> dict[str, object]:
    return {
        "backend": row.backend,
        "model": row.model,
        "rung": row.rung,
        "outcome": row.outcome,
        "status": row.status,
        "extractable": row.extractable,
        "usage_fields": dict(row.usage_fields),
        "usage_present": row.usage_present,
        "latency_seconds": row.latency_seconds,
        "observed_fields": list(row.observed_fields),
        "cause": row.cause,
    }


def _run_llm_probe(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The capability probe (D15/D16): exit 0 with any verified rung,
    exit 2 when every row is unavailable (pending — the lane-watch law:
    neither green nor red)."""
    config = load_provider_config(seams.env, path=_optional_str(flags, "config"))
    out_flag = _optional_str(flags, "out")
    if out_flag is not None:
        out_path = Path(out_flag)
    else:
        date = seams.clock.now().date().isoformat()
        out_path = (
            _main_checkout(seams) / ".artifacts" / "reports" / f"{date}-harness-llm-probe-report.md"
        )
    result = probe(
        config,
        clock=seams.clock,
        http_poster=real_poster(),
        runner=seams.runner,
        store_home=harness_home(seams.env),
        out_path=out_path,
    )
    exit_code = int(ExitCode.OK) if result.verified_count > 0 else int(ExitCode.PENDING)
    return VerbOutput(
        json_payload={
            "count": len(result.rows),
            "verified": result.verified_count,
            "report_path": str(result.report_path) if result.report_path else None,
            "rows": [_probe_row_document(row) for row in result.rows],
        },
        headers=("backend", "model", "rung", "outcome"),
        rows=tuple(
            (
                row.backend or "(unconfigured)",
                row.model or "(none)",
                row.rung or "(none)",
                row.outcome,
            )
            for row in result.rows
        ),
        exit_code=exit_code,
    )


def _rejected_document(result: Rejected) -> dict[str, object]:
    return {
        "attempts": [
            {
                "attempt": record.attempt,
                "violations": list(record.violations),
                "construction_failed": record.construction_failed,
            }
            for record in result.attempts
        ]
    }


def _run_plan_propose(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The propose verb (D16): exit 0 written; 3 no provider; 5 the
    model's proposal rejected after its bound attempts; 4 usage."""
    top_value = flags.get("top")
    top = (
        top_value
        if isinstance(top_value, int) and not isinstance(top_value, bool)
        else PROPOSE_TOP_DEFAULT
    )
    out = _required_str(flags, "out")
    now = _now_instant(seams, flags)
    config = load_provider_config(seams.env)
    client = make_client(
        config,
        clock=seams.clock,
        sleeper=seams.sleeper,
        store=EventStore(home=harness_home(seams.env)),
        runner=seams.runner,
    )
    model = default_model(config)
    if model is None:
        raise Refused("the configured provider names no model")
    with closing(_store(seams)) as conn:
        result = plan_propose(
            client,
            conn,
            now=now,
            milestone_order=MILESTONE_ORDER,
            model=model,
            out_json=Path(out + ".json"),
            out_md=Path(out + ".md"),
            store_home=harness_home(seams.env),
            clock=seams.clock,
            limit=top,
        )
    if isinstance(result, Rejected):
        return VerbOutput(
            json_payload={"rejected": _rejected_document(result)},
            headers=("outcome",),
            rows=(("rejected",),),
            exit_code=int(ExitCode.TOOLING),
        )
    return VerbOutput(
        json_payload={
            "written_json": str(result.written_json),
            "written_md": str(result.written_md),
            "chunk_count": len(result.proposal.chunks),
        },
        headers=("written", "chunks"),
        rows=((str(result.written_md), str(len(result.proposal.chunks))),),
    )


def _optional_file_text(flags: Mapping[str, object], key: str) -> str | None:
    raw = _optional_str(flags, key)
    return None if raw is None else _file_text(raw)


def _run_prompt_build(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The stage-prompt verb (D16): the complete assembled prompt on
    stdout (raw text in human mode, the envelope in JSON)."""
    plan_path = _required_str(flags, "plan")
    try:
        plan_text = Path(plan_path).read_text(encoding="utf-8")
    except OSError as error:
        raise Tooling("the dispatch plan is unreadable") from error
    parsed = parse_dispatch_plan(plan_text)
    if not isinstance(parsed, ParsedDispatchPlan):
        raise Tooling(f"the dispatch plan does not parse ({type(parsed).__name__})")
    prompt = build_prompt(
        parsed,
        chunk=_required_int(flags, "chunk"),
        stage=_required_int(flags, "stage"),
        evidence=_optional_file_text(flags, "evidence_file"),
        landed=_optional_file_text(flags, "landed_file"),
        bundle=_optional_file_text(flags, "bundle_file"),
    )
    if flags.get("log") is True:
        append(
            EventStore(home=harness_home(seams.env)),
            make_event(
                EventKind.NOTE,
                "harness",
                {
                    "verb": "prompt_build",
                    "chunk": _required_int(flags, "chunk"),
                    "stage": _required_int(flags, "stage"),
                    "prompt": prompt.text,
                },
                clock=seams.clock,
            ),
        )
    return VerbOutput(
        json_payload={
            "prompt": prompt.text,
            "parts": [{"kind": part.kind, "chars": len(part.text)} for part in prompt.parts],
            "chars": len(prompt.text),
        },
        headers=("part", "chars"),
        rows=tuple((part.kind, str(len(part.text))) for part in prompt.parts),
        raw_text=prompt.text,
    )


def _stage_report_document(result: StageReport) -> dict[str, object]:
    return {
        "v": result.v,
        "chunk": result.chunk,
        "stage": result.stage,
        "status": result.status,
        "commits": list(result.commits),
        "gates": [
            {"cmd": gate.cmd, "exit": gate.exit, "passed": gate.passed, "failed": gate.failed}
            for gate in result.gates
        ],
        "tests_added": (
            result.tests_added if isinstance(result.tests_added, int) else list(result.tests_added)
        ),
        "goldens_touched": list(result.goldens_touched),
        "deviations": list(result.deviations),
        "out_of_scope": [{"title": item.title, "body": item.body} for item in result.out_of_scope],
        "blocker": result.blocker,
        "extra": dict(result.extra),
    }


def _run_prompt_parse_report(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The report-block parser's verb (D16): exit 0 a parsed report, 1
    the typed ReportMissing/ReportMalformed finding, 4 a missing file."""
    text = _required_file_text(flags, "file")
    result = parse_stage_report(text)
    if isinstance(result, ReportBlockError):
        return VerbOutput(
            json_payload={
                "error": {
                    "kind": type(result).__name__,
                    "variant": result.variant.value,
                    **dict(result.detail),
                }
            },
            headers=("field", "value"),
            rows=(
                ("kind", type(result).__name__),
                ("variant", result.variant.value),
            ),
            exit_code=int(ExitCode.RED),
        )
    return VerbOutput(
        json_payload={"report": _stage_report_document(result)},
        headers=("field", "value"),
        rows=(
            ("chunk", str(result.chunk)),
            ("stage", str(result.stage)),
            ("status", result.status),
            ("commits", str(len(result.commits))),
            ("gates", str(len(result.gates))),
        ),
    )


#: The chunk-2 verbs (D2.10's wiring table).
_ISSUE_FLAGS_CREATE = (
    FlagSpec(name="--title", dest="title"),
    FlagSpec(name="--body-file", dest="body_file"),
    FlagSpec(name="--label", dest="label", action="append"),
    FlagSpec(
        name="--confirm-not-duplicate",
        dest="confirm_not_duplicate",
        action="store_true",
        default=False,
    ),
)
_LABEL_FLAGS = (FlagSpec(name="--label", dest="label", action="append"),)

VERBS_GH: dict[tuple[str, str], VerbSpec] = {
    ("issue", "sync"): VerbSpec(
        noun="issue",
        verb="sync",
        schema="harness/issue/sync",
        flags=(FlagSpec(name="--since", dest="since"),),
        run=_run_issue_sync,
    ),
    ("issue", "search"): VerbSpec(
        noun="issue",
        verb="search",
        schema="harness/issue/search",
        flags=(FlagSpec(name="--limit", dest="limit", default=30, type=int),),
        run=_run_issue_search,
        positionals=(PositionalSpec(name="query"),),
    ),
    ("issue", "show"): VerbSpec(
        noun="issue",
        verb="show",
        schema="harness/issue/show",
        flags=(FlagSpec(name="--refresh", dest="refresh", action="store_true", default=False),),
        run=_run_issue_show,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "rank"): VerbSpec(
        noun="issue",
        verb="rank",
        schema="harness/issue/rank",
        flags=(
            FlagSpec(name="--top", dest="top", type=int),
            FlagSpec(name="--now", dest="now"),
        ),
        run=_run_issue_rank,
    ),
    ("issue", "due"): VerbSpec(
        noun="issue",
        verb="due",
        schema="harness/issue/due",
        flags=(FlagSpec(name="--now", dest="now"),),
        run=_run_issue_due,
    ),
    ("issue", "snooze"): VerbSpec(
        noun="issue",
        verb="snooze",
        schema="harness/issue/snooze",
        flags=(
            FlagSpec(name="--until", dest="until"),
            FlagSpec(name="--reason", dest="reason"),
        ),
        run=_run_issue_snooze,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "look"): VerbSpec(
        noun="issue",
        verb="look",
        schema="harness/issue/look",
        flags=(
            FlagSpec(name="--found", dest="found"),
            FlagSpec(name="--until", dest="until"),
        ),
        run=_run_issue_look,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "outbox-list"): VerbSpec(
        noun="issue",
        verb="outbox-list",
        schema="harness/issue/outbox-list",
        flags=(),
        run=_run_issue_outbox_list,
    ),
    ("issue", "outbox-retry"): VerbSpec(
        noun="issue",
        verb="outbox-retry",
        schema="harness/issue/outbox-retry",
        flags=(),
        run=_run_issue_outbox_retry,
    ),
    ("issue", "labels-check"): VerbSpec(
        noun="issue",
        verb="labels-check",
        schema="harness/issue/labels-check",
        flags=(FlagSpec(name="--all", dest="all", action="store_true", default=False),),
        run=_run_labels_check,
        positionals=(PositionalSpec(name="number", type=int, optional=True),),
    ),
    ("issue", "create"): VerbSpec(
        noun="issue",
        verb="create",
        schema="harness/issue/create",
        flags=_ISSUE_FLAGS_CREATE,
        run=_run_issue_create,
    ),
    ("issue", "close"): VerbSpec(
        noun="issue",
        verb="close",
        schema="harness/issue/close",
        flags=(FlagSpec(name="--evidence-file", dest="evidence_file"),),
        run=_run_issue_close,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "reopen"): VerbSpec(
        noun="issue",
        verb="reopen",
        schema="harness/issue/reopen",
        flags=(FlagSpec(name="--new-information", dest="new_information"),),
        run=_run_issue_reopen,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "comment"): VerbSpec(
        noun="issue",
        verb="comment",
        schema="harness/issue/comment",
        flags=(FlagSpec(name="--body-file", dest="body_file"),),
        run=_run_issue_comment,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "edit"): VerbSpec(
        noun="issue",
        verb="edit",
        schema="harness/issue/edit",
        flags=(
            FlagSpec(name="--title", dest="title"),
            FlagSpec(name="--body-file", dest="body_file"),
        ),
        run=_run_issue_edit,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "label-add"): VerbSpec(
        noun="issue",
        verb="label-add",
        schema="harness/issue/label-add",
        flags=_LABEL_FLAGS,
        run=_run_label_add,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "label-remove"): VerbSpec(
        noun="issue",
        verb="label-remove",
        schema="harness/issue/label-remove",
        flags=_LABEL_FLAGS,
        run=_run_label_remove,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "label-set"): VerbSpec(
        noun="issue",
        verb="label-set",
        schema="harness/issue/label-set",
        flags=_LABEL_FLAGS,
        run=_run_label_set,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("issue", "link"): VerbSpec(
        noun="issue",
        verb="link",
        schema="harness/issue/link",
        flags=(FlagSpec(name="--kind", dest="kind"),),
        run=_run_issue_link,
        positionals=(PositionalSpec(name="a", type=int), PositionalSpec(name="b", type=int)),
    ),
    ("issue", "flaky-record"): VerbSpec(
        noun="issue",
        verb="flaky-record",
        schema="harness/issue/flaky-record",
        flags=(
            FlagSpec(name="--test", dest="test"),
            FlagSpec(name="--binary", dest="binary"),
            FlagSpec(name="--context", dest="context"),
            FlagSpec(name="--observation-file", dest="observation_file"),
        ),
        run=_run_issue_flaky_record,
    ),
    ("issue", "milestone-set"): VerbSpec(
        noun="issue",
        verb="milestone-set",
        schema="harness/issue/milestone-set",
        flags=(),
        run=_run_issue_milestone_set,
        positionals=(PositionalSpec(name="number", type=int), PositionalSpec(name="milestone")),
    ),
    ("milestone", "list"): VerbSpec(
        noun="milestone",
        verb="list",
        schema="harness/milestone/list",
        flags=(FlagSpec(name="--state", dest="state", default="open"),),
        run=_run_milestone_list,
    ),
    ("milestone", "create"): VerbSpec(
        noun="milestone",
        verb="create",
        schema="harness/milestone/create",
        flags=(
            FlagSpec(name="--title", dest="title"),
            FlagSpec(name="--description", dest="description"),
            FlagSpec(name="--due-on", dest="due_on"),
        ),
        run=_run_milestone_create,
    ),
    ("milestone", "edit"): VerbSpec(
        noun="milestone",
        verb="edit",
        schema="harness/milestone/edit",
        flags=(
            FlagSpec(name="--title", dest="title"),
            FlagSpec(name="--description", dest="description"),
            FlagSpec(name="--due-on", dest="due_on"),
        ),
        run=_run_milestone_edit,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
    ("milestone", "close"): VerbSpec(
        noun="milestone",
        verb="close",
        schema="harness/milestone/close",
        flags=(),
        run=_run_milestone_close,
        positionals=(PositionalSpec(name="number", type=int),),
    ),
}

# --- pr verb wiring (D16): the script child rides the seams; the gh
# --- reads ride the client; the CLI renders and maps exit codes only.


def _pr_script(seams: Seams) -> Path:
    return script_path(seams.runner, "pr-watch.sh")


def _pr_store(seams: Seams) -> EventStore:
    return EventStore(home=harness_home(seams.env))


def _pr_status_document(status: PrStatus) -> dict[str, object]:
    return {
        "pr": status.pr,
        "state": status.state,
        "merge_state_status": status.merge_state_status,
        "behind": status.behind,
        "head_ref_name": status.head_ref_name,
        "base_ref_name": status.base_ref_name,
        "head_ref_oid": status.head_ref_oid,
        "counts": dataclasses.asdict(status.counts),
        "checks": [dataclasses.asdict(row) for row in status.checks],
        "failed_excerpts": [dataclasses.asdict(row) for row in status.failed_excerpts],
    }


def _run_pr_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    result = pr_status(
        seams.runner,
        _pr_script(seams),
        _required_int(flags, "pr"),
        store=_pr_store(seams),
        clock=seams.clock,
        sleeper=seams.sleeper,
    )
    return VerbOutput(
        json_payload={"status": _pr_status_document(result.status), "exit_code": result.exit_code},
        headers=("class", "check", "seconds", "url"),
        rows=tuple(
            (
                row.check_class,
                row.name,
                "-" if row.duration_seconds is None else str(row.duration_seconds),
                row.url or "",
            )
            for row in result.status.checks
        ),
        exit_code=result.exit_code,
    )


#: The wait outcome union mapped onto the contract's exit codes (D4).
_WAIT_EXIT_CODES: dict[type[object], int] = {
    Green: 0,
    Failing: 1,
    PrClosed: 0,
    BehindOrDirty: 3,
    PendingTimeout: 2,
}


def _run_pr_wait(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    outcome = pr_wait(
        seams.runner,
        _pr_script(seams),
        _required_int(flags, "pr"),
        timeout_minutes=_required_int(flags, "timeout_minutes"),
        interval_seconds=_required_int(flags, "interval_seconds"),
        store=_pr_store(seams),
        clock=seams.clock,
        sleeper=seams.sleeper,
    )
    payload: dict[str, object] = {"outcome": type(outcome).__name__}
    payload.update(dataclasses.asdict(outcome))
    return VerbOutput(
        json_payload=payload,
        headers=("outcome",),
        rows=((type(outcome).__name__,),),
        exit_code=_WAIT_EXIT_CODES[type(outcome)],
    )


def _run_pr_rebase(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    pr_rebase(
        seams.runner,
        _pr_script(seams),
        _required_int(flags, "pr"),
        Path(_required_str(flags, "worktree")),
        branch=_optional_str(flags, "branch"),
        store=_pr_store(seams),
        clock=seams.clock,
        sleeper=seams.sleeper,
    )
    return VerbOutput(
        json_payload={"outcome": "Rebased"},
        headers=("outcome",),
        rows=(("Rebased",),),
    )


def _run_pr_open(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    outcome = pr_open(
        _gh_client(seams),
        seams.runner,
        Path(_required_str(flags, "worktree")),
        title=_required_str(flags, "title"),
        body_path=Path(_required_str(flags, "body_file")),
        draft=flags.get("draft") is True,
    )
    return VerbOutput(
        json_payload={
            "outcome": type(outcome).__name__,
            "number": outcome.number,
            "url": outcome.url,
        },
        headers=("outcome", "number", "url"),
        rows=((type(outcome).__name__, str(outcome.number), outcome.url or ""),),
    )


def _run_pr_bundle(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    bundle = pr_bundle(
        _gh_client(seams),
        seams.runner,
        _pr_script(seams),
        _required_int(flags, "pr"),
        home=harness_home(seams.env),
        store=_pr_store(seams),
        clock=seams.clock,
        run_id=_optional_str(flags, "run"),
    )
    return VerbOutput(
        json_payload={
            "bundle_path": str(bundle.bundle_path),
            "state": bundle.state,
            "merge_state_status": bundle.merge_state_status,
            "failed": [
                {
                    "name": check.name,
                    "excerpt": check.excerpt,
                    "run_id": check.run_id,
                    "job_id": check.job_id,
                    "full_log_path": (
                        str(check.full_log_path) if check.full_log_path is not None else None
                    ),
                }
                for check in bundle.failed
            ],
        },
        headers=("failed-check", "log"),
        rows=tuple(
            (
                check.name,
                str(check.full_log_path) if check.full_log_path is not None else "",
            )
            for check in bundle.failed
        ),
    )


def _run_pr_watch_merge(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    outcome = pr_watch_merge(
        _gh_client(seams),
        _required_int(flags, "pr"),
        interval_seconds=_required_int(flags, "interval_seconds"),
        timeout_seconds=_required_int(flags, "timeout_seconds"),
        sleeper=seams.sleeper,
        clock=seams.clock,
    )
    return VerbOutput(
        json_payload={"merged": outcome.merged, "merge_commit_sha": outcome.merge_commit_sha},
        headers=("merged", "merge-commit"),
        rows=((str(outcome.merged), outcome.merge_commit_sha or ""),),
    )


def _run_pr_merge(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    # Validate before any child runs: a missing flag is Usage (exit 4),
    # never a runner failure that would mask it as exit 5.
    number = _required_int(flags, "pr")
    verified_sha = _required_str(flags, "verified_sha")
    outcome = pr_merge(
        _gh_client(seams),
        seams.runner,
        _pr_script(seams),
        number,
        verified_sha=verified_sha,
        sleeper=seams.sleeper,
        clock=seams.clock,
        store=_pr_store(seams),
    )
    return VerbOutput(
        json_payload={"merged": outcome.merged, "merge_commit_sha": outcome.merge_commit_sha},
        headers=("merged", "merge-commit"),
        rows=((str(outcome.merged), outcome.merge_commit_sha or ""),),
    )


#: The chunk-5 verbs (D16's surface table).
VERBS_PR: dict[tuple[str, str], VerbSpec] = {
    ("pr", "status"): VerbSpec(
        noun="pr",
        verb="status",
        schema="harness/pr/status",
        flags=(),
        run=_run_pr_status,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
    ("pr", "wait"): VerbSpec(
        noun="pr",
        verb="wait",
        schema="harness/pr/wait",
        flags=(
            FlagSpec(
                name="--timeout-minutes",
                dest="timeout_minutes",
                default=WAIT_TIMEOUT_MINUTES,
                type=int,
            ),
            FlagSpec(
                name="--interval-seconds",
                dest="interval_seconds",
                default=WAIT_INTERVAL_SECONDS,
                type=int,
            ),
        ),
        run=_run_pr_wait,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
    ("pr", "rebase"): VerbSpec(
        noun="pr",
        verb="rebase",
        schema="harness/pr/rebase",
        flags=(FlagSpec(name="--branch", dest="branch"),),
        run=_run_pr_rebase,
        positionals=(PositionalSpec(name="pr", type=int), PositionalSpec(name="worktree")),
    ),
    ("pr", "open"): VerbSpec(
        noun="pr",
        verb="open",
        schema="harness/pr/open",
        flags=(
            FlagSpec(name="--worktree", dest="worktree"),
            FlagSpec(name="--title", dest="title"),
            FlagSpec(name="--body-file", dest="body_file"),
            FlagSpec(name="--draft", dest="draft", action="store_true", default=False),
        ),
        run=_run_pr_open,
    ),
    ("pr", "bundle"): VerbSpec(
        noun="pr",
        verb="bundle",
        schema="harness/pr/bundle",
        flags=(FlagSpec(name="--run", dest="run"),),
        run=_run_pr_bundle,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
    ("pr", "watch-merge"): VerbSpec(
        noun="pr",
        verb="watch-merge",
        schema="harness/pr/watch-merge",
        flags=(
            FlagSpec(
                name="--interval-seconds",
                dest="interval_seconds",
                default=WATCH_INTERVAL_SECONDS,
                type=int,
            ),
            FlagSpec(
                name="--timeout-seconds",
                dest="timeout_seconds",
                default=WATCH_TIMEOUT_SECONDS,
                type=int,
            ),
        ),
        run=_run_pr_watch_merge,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
    ("pr", "merge"): VerbSpec(
        noun="pr",
        verb="merge",
        schema="harness/pr/merge",
        flags=(FlagSpec(name="--verified-sha", dest="verified_sha"),),
        run=_run_pr_merge,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
}

# --- chunk-10 git verb wiring: parse and render only — the dance's
# --- command sequence lives in git/stack.py (the module law); the
# --- payload carries the outcome's typed fields, the human table the
# --- fields a human acts on (D12).


def _rebase_stack_document(outcome: RebaseOutcome) -> dict[str, object]:
    return {
        "outcome": type(outcome).__name__,
        "branch": outcome.branch,
        "worktree": str(outcome.worktree),
        "landed_tip": outcome.landed_tip,
        "pre_head": outcome.pre_head,
        "head": outcome.head,
        "rewritten": outcome.rewritten,
        "dropped": outcome.dropped,
        "verified": outcome.verified,
        "pushed": outcome.pushed,
        "failed_stage": outcome.failed_stage,
    }


def _rebase_stack_rows(outcome: RebaseOutcome) -> tuple[tuple[str, ...], ...]:
    def _flag(value: bool) -> str:
        return "yes" if value else "no"

    return (
        ("branch", outcome.branch),
        ("dropped", str(outcome.dropped)),
        ("rewritten", _flag(outcome.rewritten)),
        ("verified", _flag(outcome.verified)),
        ("pushed", _flag(outcome.pushed)),
        ("failed-stage", outcome.failed_stage if outcome.failed_stage is not None else "-"),
        ("head", outcome.head),
    )


def _run_git_rebase_stack(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    worktree_raw = _optional_str(flags, "worktree")
    outcome = rebase_stack(
        seams.runner,
        _pr_store(seams),
        seams.clock,
        landed=_required_str(flags, "landed"),
        branch=_required_str(flags, "branch"),
        worktree=Path(worktree_raw) if worktree_raw is not None else None,
    )
    return VerbOutput(
        json_payload=_rebase_stack_document(outcome),
        headers=("field", "value"),
        rows=_rebase_stack_rows(outcome),
        # A failed verification pair is the contract's red slot (D9):
        # the checked condition "the rewritten chain passes the pair"
        # is unmet — never conflated with refused.
        exit_code=int(ExitCode.RED) if outcome.failed_stage is not None else int(ExitCode.OK),
    )


#: The chunk-10 verbs (D1's surface rows).
VERBS_GIT: dict[tuple[str, str], VerbSpec] = {
    ("git", "rebase-stack"): VerbSpec(
        noun="git",
        verb="rebase-stack",
        schema="harness/git/rebase-stack",
        flags=(
            FlagSpec(name="--landed", dest="landed"),
            FlagSpec(name="--branch", dest="branch"),
            FlagSpec(name="--worktree", dest="worktree"),
        ),
        run=_run_git_rebase_stack,
    ),
}

# --- chunk-8 dispatch verb wiring (plan §11's verbs): the handlers
# --- construct the orchestrator's Seams over the CLI seams and call
# --- the library verbs; parsing and rendering only (the module law). ---


def _dispatch_seams(
    seams: Seams,
) -> tuple[OrchestratorSeams, sqlite3.Connection, sqlite3.Connection]:
    """The orchestrator's seams over the CLI's: the ledger opened and
    migrated (the caller closes it), the opencode runner the default
    (the plan §2 verdict; the zcode runner ships beside it), and the
    provider file's roster overrides (a malformed file stops the verbs
    here, exit 5 — as it does for every llm verb)."""
    home = harness_home(seams.env)
    store = EventStore(home=home)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    dispatch_ledger.migrate(ledger)
    client = GhClient(runner=seams.runner, clock=seams.clock, sleeper=seams.sleeper, store=store)
    agent_runner = OpencodeRunner(spawner=PopenSpawner(), home=home, store=store, clock=seams.clock)
    issues_conn = issues_store.connect(issues_db_path(seams.env))
    issues_store.migrate(issues_conn)
    orchestrator = OrchestratorSeams(
        runner=seams.runner,
        client=client,
        agent_runner=agent_runner,
        store=store,
        ledger=ledger,
        clock=seams.clock,
        sleeper=seams.sleeper,
        home=home,
        main_checkout=_main_checkout(seams),
        scratch_dir=_doctor_scratch(seams),
        meminfo_path=DISPATCH_MEMINFO_PATH,
        proc_root=DISPATCH_PROC_ROOT,
        script=script_path(seams.runner, "pr-watch.sh"),
        target_env={},
        issues_conn=issues_conn,
        roster_variants=dict(load_provider_config(seams.env).roster_variants),
    )
    return orchestrator, ledger, issues_conn


def _dispatch_outcome_output(outcome: DispatchOutcome) -> VerbOutput:
    """The outcome's rendering and its contract exit: completed 0,
    parked/pending 2 (neither green nor red), failed 1, aborted 3."""
    exit_codes: dict[str, int] = {
        Verdict.COMPLETED.value: int(ExitCode.OK),
        Verdict.PARKED.value: int(ExitCode.PENDING),
        Verdict.PENDING.value: int(ExitCode.PENDING),
        Verdict.FAILED.value: int(ExitCode.RED),
        Verdict.ABORTED.value: int(ExitCode.REFUSED),
    }
    payload: dict[str, object] = {
        "run_id": outcome.run_id,
        "state": outcome.state.value,
        "verdict": outcome.verdict.value,
        "pr": outcome.pr,
        "pr_url": outcome.pr_url,
        "error_reason": outcome.error_reason,
    }
    return VerbOutput(
        json_payload=payload,
        headers=("run", "state", "verdict", "pr"),
        rows=(
            (
                outcome.run_id,
                outcome.state.value,
                outcome.verdict.value,
                str(outcome.pr) if outcome.pr is not None else "-",
            ),
        ),
        exit_code=exit_codes[outcome.verdict.value],
    )


def _run_dispatch_run(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    plan = _required_str(flags, "plan")
    all_ready = flags.get("all_ready") is True
    compressed = flags.get("compressed") is True
    raw_from = _optional_str(flags, "from")
    needs_rows = _needs_rows(flags)
    max_parallel = _optional_int(flags, "max_parallel")
    # The conflict validations run before any seam opens (D1): usage is
    # the caller's misusing, never the world's state.
    if all_ready and flags.get("chunk") is not None:
        raise Usage
    if compressed and all_ready:
        raise Usage
    if compressed and raw_from is not None:
        raise Usage
    if needs_rows and not all_ready:
        raise Usage
    if max_parallel is not None and not 1 <= max_parallel <= MAX_LIVE_SESSIONS:
        raise Usage
    from_state: RunState | None = None
    if raw_from is not None:
        try:
            from_state = RunState(raw_from)
        except ValueError as error:
            raise Usage from error
    if all_ready:
        return _run_dispatch_run_all_ready(seams, plan, needs_rows, max_parallel, flags)
    spec = RunSpec(
        plan_path=Path(plan),
        chunk=_required_int(flags, "chunk"),
        no_merge=flags.get("no_merge") is True,
        milestone=_optional_str(flags, "milestone"),
        from_state=from_state,
        compressed=compressed,
    )
    orchestrator, ledger, issues_conn = _dispatch_seams(seams)
    with closing(ledger), closing(issues_conn):
        outcome = run_dispatch(orchestrator, spec)
    return _dispatch_outcome_output(outcome)


def _run_dispatch_run_all_ready(
    seams: Seams,
    plan: str,
    needs_rows: tuple[str, ...],
    max_parallel: int | None,
    flags: Mapping[str, object],
) -> VerbOutput:
    """The scheduler path (D1): each eligible chunk runs as a child
    ``dispatch run`` process; the loop owns the cap and the stagger, and
    the round's ``--no-merge``/``--milestone`` ride through to every
    child (the unattended merge is the default — design §17 point B)."""
    orchestrator_seams, ledger, issues_conn = _dispatch_seams(seams)
    scheduler = SchedulerSeams(
        client=orchestrator_seams.client,
        ledger=ledger,
        clock=seams.clock,
        sleeper=seams.sleeper,
        spawner=PopenRunSpawner(),
        python=sys.executable,
    )
    with closing(ledger), closing(issues_conn):
        outcome = run_ready_chunks(
            scheduler,
            plan_path=Path(plan),
            needs=needs_rows,
            max_parallel=DEFAULT_MAX_PARALLEL if max_parallel is None else max_parallel,
            no_merge=flags.get("no_merge") is True,
            milestone=_optional_str(flags, "milestone"),
        )
    return _scheduler_output(outcome)


def _scheduler_output(outcome: SchedulerOutcome) -> VerbOutput:
    """The scheduler outcome's rendering and its contract exit (D1):
    every child exited 0 → 0; any child nonzero → 1; nothing launchable
    at entry, nothing in flight and nothing landed → 3 (the ready
    precondition did not hold; nothing was changed)."""
    if outcome.started:
        red = any(entry.exit_code != 0 for entry in outcome.started)
        exit_code = int(ExitCode.RED) if red else int(ExitCode.OK)
    elif outcome.landed:
        exit_code = int(ExitCode.OK)
    else:
        exit_code = int(ExitCode.REFUSED)
    rows: list[tuple[str, ...]] = []
    for entry in outcome.started:
        disposition = "failed" if entry.exit_code != 0 else "started"
        rows.append((str(entry.chunk), disposition, str(entry.exit_code)))
    for chunk in outcome.landed:
        rows.append((str(chunk), "landed", "-"))
    for chunk in outcome.active:
        rows.append((str(chunk), "active", "-"))
    for blocked in outcome.blocked:
        deps = ",".join(str(dep) for dep in sorted(blocked.deps))
        rows.append((str(blocked.chunk), "blocked", deps))
    return VerbOutput(
        json_payload={
            "mode": "all_ready",
            "started": [
                {"chunk": entry.chunk, "exit_code": entry.exit_code} for entry in outcome.started
            ],
            "landed": list(outcome.landed),
            "active": list(outcome.active),
            "blocked": [
                {"chunk": blocked.chunk, "deps": sorted(blocked.deps)}
                for blocked in outcome.blocked
            ],
            "failed": list(outcome.failed),
        },
        headers=("chunk", "disposition", "detail"),
        rows=tuple(rows),
        exit_code=exit_code,
    )


def _run_dispatch_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    _orchestrator, ledger, _issues = _dispatch_seams(seams)
    with closing(ledger), closing(_issues):
        runs = dispatch_status(ledger)
    run_filter = _optional_str(flags, "run")
    if run_filter is not None:
        runs = tuple(run for run in runs if run.run_id.startswith(run_filter))
    rows = tuple(
        (
            run.run_id,
            run.state.value,
            str(run.chunk_id),
            str(run.fixup_attempts),
            str(run.pr) if run.pr is not None else "-",
        )
        for run in runs
    )
    return VerbOutput(
        json_payload={
            "count": len(runs),
            "runs": [
                {
                    "run_id": run.run_id,
                    "state": run.state.value,
                    "chunk": run.chunk_id,
                    "fixup_attempts": run.fixup_attempts,
                    "pr": run.pr,
                    "error_reason": run.error_reason,
                }
                for run in runs
            ],
        },
        headers=("run", "state", "chunk", "fixups", "pr"),
        rows=rows,
    )


def _run_dispatch_resume(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    orchestrator, ledger, issues_conn = _dispatch_seams(seams)
    with closing(ledger), closing(issues_conn):
        outcome = resume_run(orchestrator, _required_str(flags, "run"))
    return _dispatch_outcome_output(outcome)


def _run_dispatch_finish(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    orchestrator, ledger, issues_conn = _dispatch_seams(seams)
    with closing(ledger), closing(issues_conn):
        outcome = finish_run(orchestrator, _required_str(flags, "run"))
    return _dispatch_outcome_output(outcome)


def _run_dispatch_abort(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    orchestrator, ledger, issues_conn = _dispatch_seams(seams)
    with closing(ledger), closing(issues_conn):
        outcome = abort_run(orchestrator, _required_str(flags, "run"))
    return VerbOutput(
        json_payload={
            "run_id": outcome.run_id,
            "state": outcome.state.value,
            "signalled": list(outcome.signalled),
        },
        headers=("run", "state", "signalled"),
        rows=(
            (
                outcome.run_id,
                outcome.state.value,
                ",".join(str(pid) for pid in outcome.signalled) or "-",
            ),
        ),
    )


#: The chunk-8 verbs (the plan §11 surface rows).
VERBS_DISPATCH: dict[tuple[str, str], VerbSpec] = {
    ("dispatch", "run"): VerbSpec(
        noun="dispatch",
        verb="run",
        schema="harness/dispatch/run",
        flags=(
            FlagSpec(name="--plan", dest="plan"),
            FlagSpec(name="--chunk", dest="chunk", type=int),
            FlagSpec(name="--no-merge", dest="no_merge", action="store_true", default=False),
            FlagSpec(name="--milestone", dest="milestone"),
            FlagSpec(name="--from", dest="from"),
            FlagSpec(name="--all-ready", dest="all_ready", action="store_true", default=False),
            FlagSpec(name="--max-parallel", dest="max_parallel", type=int),
            FlagSpec(name="--needs", dest="needs", action="append"),
            FlagSpec(name="--compressed", dest="compressed", action="store_true", default=False),
        ),
        run=_run_dispatch_run,
    ),
    ("dispatch", "status"): VerbSpec(
        noun="dispatch",
        verb="status",
        schema="harness/dispatch/status",
        flags=(FlagSpec(name="--run", dest="run"),),
        run=_run_dispatch_status,
    ),
    ("dispatch", "resume"): VerbSpec(
        noun="dispatch",
        verb="resume",
        schema="harness/dispatch/resume",
        flags=(),
        run=_run_dispatch_resume,
        positionals=(PositionalSpec(name="run"),),
    ),
    ("dispatch", "finish"): VerbSpec(
        noun="dispatch",
        verb="finish",
        schema="harness/dispatch/finish",
        flags=(),
        run=_run_dispatch_finish,
        positionals=(PositionalSpec(name="run"),),
    ),
    ("dispatch", "abort"): VerbSpec(
        noun="dispatch",
        verb="abort",
        schema="harness/dispatch/abort",
        flags=(),
        run=_run_dispatch_abort,
        positionals=(PositionalSpec(name="run"),),
    ),
}


# --- chunk-9 usage verb wiring (stage-1 chunk-9 plan D5): the report
# --- reads the ledger's stage runs and folds them; exit 0 always (a
# --- report never refuses). ---


def _usage_cell(value: int | None) -> str:
    return "-" if value is None else str(value)


def _run_usage_report(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    since_raw = _optional_str(flags, "since")
    since: str | None = None
    if since_raw is not None:
        # The same --until grammar as issue snooze (D5), over the
        # injected clock's now.
        since = issues_due.parse_until(since_raw, now=seams.clock.now()).isoformat()
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    dispatch_ledger.migrate(ledger)
    with closing(ledger):
        rows = usage_rows(ledger, since_started_at=since)
    groups = aggregate_usage(rows)
    return VerbOutput(
        json_payload={
            "count": len(groups),
            "groups": [
                {
                    "chunk": group.chunk,
                    "stage": group.stage,
                    "model": group.model,
                    "attempts": group.attempts,
                    "retries": group.retries,
                    "prompt_tokens": group.prompt_tokens,
                    "completion_tokens": group.completion_tokens,
                    "total_tokens": group.total_tokens,
                    "unknown_stages": group.unknown_stages,
                }
                for group in groups
            ],
        },
        headers=(
            "chunk",
            "stage",
            "model",
            "attempts",
            "retries",
            "prompt",
            "completion",
            "total",
            "unknown",
        ),
        rows=tuple(
            (
                str(group.chunk),
                str(group.stage),
                group.model or "-",
                str(group.attempts),
                str(group.retries),
                _usage_cell(group.prompt_tokens),
                _usage_cell(group.completion_tokens),
                _usage_cell(group.total_tokens),
                str(group.unknown_stages),
            )
            for group in groups
        ),
    )


#: The chunk-9 usage verb (stage-1 chunk-9 plan D5).
VERBS_USAGE: dict[tuple[str, str], VerbSpec] = {
    ("usage", "report"): VerbSpec(
        noun="usage",
        verb="report",
        schema="harness/usage/report",
        flags=(FlagSpec(name="--since", dest="since"),),
        run=_run_usage_report,
    ),
}


# --- chunk-9 status-view verb wiring (stage-1 chunk-9 plan D4/D6): the
# --- handlers GATHER with the existing read functions and compose; the
# --- view module folds. No verb logic here beyond the gather. ---


def _pr_counts_document(counts: StatusCounts) -> dict[str, int]:
    """The checks row (D4's shape): the script's counts mapped onto the
    view's field names (the wire spelling of ``passed`` stays in the
    pr layer)."""
    return {
        "total": counts.passed + counts.failed + counts.pending + counts.skipped,
        "success": counts.passed,
        "pending": counts.pending,
        "failed": counts.failed,
        "skipped": counts.skipped,
    }


def _status_prs(seams: Seams, runs: Sequence[dispatch_ledger.Run]) -> list[dict[str, object]]:
    """One ``pr_status`` child per in-flight run's PR (D4: the harness's
    own watch targets); a failed read is an unknown row — a report
    never refuses on a check it could not make (the ``gates_status``
    parity law). The script path resolves lazily: no runs, no child,
    no resolution."""
    rows: list[dict[str, object]] = []
    store = EventStore(home=harness_home(seams.env))
    for run in runs:
        if run.pr is None:
            continue
        try:
            result = pr_status(
                seams.runner,
                script_path(seams.runner, "pr-watch.sh"),
                run.pr,
                store=store,
                clock=seams.clock,
                sleeper=seams.sleeper,
            )
        except HarnessError:
            rows.append({"pr": run.pr, "state": None, "merge_state_status": None, "checks": None})
            continue
        status = result.status
        rows.append(
            {
                "pr": run.pr,
                "state": status.state,
                "merge_state_status": status.merge_state_status,
                "checks": _pr_counts_document(status.counts),
            }
        )
    return rows


def _run_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    del flags
    now = seams.clock.now()
    with closing(_store(seams)) as conn:
        issues = issues_store.all_issues(conn)
        due = issues_due.due_rows(conn, now=now)
        ranked = issues_rank.rank(_rank_rows(conn), now=now, milestone_order=MILESTONE_ORDER)
    lanes = _wt_lanes(seams)
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    dispatch_ledger.migrate(ledger)
    try:
        runs = [run for run in dispatch_status(ledger) if run.state not in TERMINAL_STATES]
        waiting_q = queue_waiting_entries(ledger)
        ejected_q = queue_ejected_entries(ledger)
        in_flight_q = queue_batch_in_flight(ledger)
        batch_summary: QueueBatchStatus | None = None
        if in_flight_q is not None:
            members_q = queue_members_of(ledger, in_flight_q.batch_id)
            landed_q = sum(1 for m in members_q if m.state is EntryState.LANDED)
            batch_summary = QueueBatchStatus(
                batch_id=in_flight_q.batch_id,
                state=in_flight_q.state.value,
                landed=landed_q,
                size=len(members_q),
            )
        merge_queue = QueueStatusSection(
            waiting=len(waiting_q),
            ejected=len(ejected_q),
            batch=batch_summary,
        )
    finally:
        ledger.close()
    payload = compose_status_document(
        due=due,
        queue_top=ranked,
        milestones=milestone_progress(issues),
        worktrees=[status_row_document(fact, cls) for fact, cls in lanes],
        runs=runs,
        prs=_status_prs(seams, runs),
        generated_at=now.isoformat(),
        merge_queue=merge_queue,
    )
    return VerbOutput(
        json_payload=payload,
        headers=("section", "summary"),
        rows=status_summary_rows(payload),
    )


def _run_milestone_progress(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    del flags
    with closing(_store(seams)) as conn:
        issues = issues_store.all_issues(conn)
    rows = milestone_progress(issues)
    counted = [issue.fetched_at for issue in issues if issue.milestone is not None]
    document: dict[str, object] = {
        "count": len(rows),
        # The P6 display law: a cached read shows its fetched_at (the
        # max over the counted rows; None when the cache carries no
        # milestone-bearing row).
        "fetched_at": max(counted) if counted else None,
        "milestones": [
            {"milestone": row.milestone, "open": row.open, "closed": row.closed} for row in rows
        ],
    }
    return VerbOutput(
        json_payload=document,
        headers=("milestone", "open", "closed"),
        rows=tuple((row.milestone, str(row.open), str(row.closed)) for row in rows),
    )


#: The chunk-9 status-view verbs (stage-1 chunk-9 plan D4/D6): the
#: aggregate view noun and the cache-only milestone progress verb.
VERBS_STATUS: dict[tuple[str, str], VerbSpec] = {
    ("status", ""): VerbSpec(
        noun="status",
        verb="",
        schema="harness/status",
        flags=(),
        run=_run_status,
    ),
    ("milestone", "progress"): VerbSpec(
        noun="milestone",
        verb="progress",
        schema="harness/milestone/progress",
        flags=(),
        run=_run_milestone_progress,
    ),
}

# --- chunk-2 merge-queue verb wiring (stage-1 chunk-2 plan §6, D12):
# --- the ledger opened and migrated per verb, the document built by
# --- report.py, rendered here; the report never refuses (exit 0). ---


def _queue_seams(seams: Seams, ledger: sqlite3.Connection) -> QueueSeams:
    """The queue effects' seams over the CLI's (the orchestrator's
    wiring: the harness home is the leases home, the proc root is the
    production one — tests inject their own through the library)."""
    home = harness_home(seams.env)
    return QueueSeams(
        main_checkout=_main_checkout(seams),
        runner=seams.runner,
        client=GhClient(
            runner=seams.runner,
            clock=seams.clock,
            sleeper=seams.sleeper,
            store=EventStore(home=home),
        ),
        ledger=ledger,
        store=EventStore(home=home),
        clock=seams.clock,
        sleeper=seams.sleeper,
        home=home,
        scratch_dir=_doctor_scratch(seams),
        watch_script=script_path(seams.runner, "pr-watch.sh"),
        proc_root=DISPATCH_PROC_ROOT,
    )


def _run_queue_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    with closing(ledger):
        dispatch_ledger.migrate(ledger)
        document = status_document(ledger)
    return VerbOutput(
        json_payload=document,
        headers=QUEUE_STATUS_HEADERS,
        rows=queue_status_rows(document),
    )


def _run_queue_abort(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    batch_id = _required_int(flags, "batch")
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    with closing(ledger):
        dispatch_ledger.migrate(ledger)
        done = abort_queue_batch(_queue_seams(seams, ledger), batch_id)
    return VerbOutput(
        json_payload={
            "batch_id": done.batch_id,
            "closed_pr": done.closed_pr,
            "returned": list(done.returned),
        },
        headers=("returned",),
        rows=tuple((str(pr),) for pr in done.returned),
    )


def _run_queue_run(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """``queue run`` (stage-1 chunk-3 plan D16): the loop drives
    walk-less entries and due steps; the outcome document carries the
    exit code."""
    once = bool(flags.get("once"))
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    with closing(ledger):
        dispatch_ledger.migrate(ledger)
        result = run_queue(_queue_seams(seams, ledger), once=once)
    return VerbOutput(
        json_payload=result.document,
        headers=RUN_HEADERS,
        rows=run_rows(result.document),
        exit_code=result.exit_code,
    )


def _run_queue_add(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """``queue add <pr> [--force-batch]`` (stage-1 chunk-4 plan D14):
    validate through pr_merge's guards + linearity + evidence, enqueue
    without a walk, and report the plan."""
    pr = _required_int(flags, "pr")
    force_batch = bool(flags.get("force_batch"))
    home = harness_home(seams.env)
    ledger = dispatch_ledger.connect(home / dispatch_ledger.LEDGER_DB_NAME)
    with closing(ledger):
        dispatch_ledger.migrate(ledger)
        outcome = queue_add(_queue_seams(seams, ledger), pr, force_batch=force_batch)
    document = queue_add_document(outcome)
    return VerbOutput(
        json_payload=document,
        headers=QUEUE_ADD_HEADERS,
        rows=queue_add_rows(document),
    )


VERBS_QUEUE: dict[tuple[str, str], VerbSpec] = {
    ("queue", "add"): VerbSpec(
        noun="queue",
        verb="add",
        schema="harness/queue/add",
        flags=(
            FlagSpec(name="--force-batch", dest="force_batch", default=False, action="store_true"),
        ),
        run=_run_queue_add,
        positionals=(PositionalSpec(name="pr", type=int),),
    ),
    ("queue", "status"): VerbSpec(
        noun="queue",
        verb="status",
        schema="harness/queue/status",
        flags=(),
        run=_run_queue_status,
    ),
    ("queue", "abort"): VerbSpec(
        noun="queue",
        verb="abort",
        schema="harness/queue/abort",
        flags=(),
        run=_run_queue_abort,
        positionals=(PositionalSpec(name="batch", type=int),),
    ),
    ("queue", "run"): VerbSpec(
        noun="queue",
        verb="run",
        schema="harness/queue/run",
        flags=(FlagSpec(name="--once", dest="once", default=False, action="store_true"),),
        run=_run_queue_run,
    ),
}

# --- chunk-4 worktree/cache/gates verb wiring: construct the seams,
# --- call the library verbs, map the typed results to a VerbOutput
# --- (D17's exit codes live here; the library stays contract-free). ---


def _main_checkout(seams: Seams) -> Path:
    """The injected main checkout, else the config resolution (D1)."""
    if seams.main_checkout is not None:
        return seams.main_checkout.resolve()
    return config_main_checkout(seams.runner)


def _doctor_scratch(seams: Seams) -> Path:
    """The injected scratch dir for the doctor seam, else the config
    default (D6: production writes under /var/tmp/taskboard-harness)."""
    return seams.doctor_scratch_dir if seams.doctor_scratch_dir is not None else DOCTOR_SCRATCH_DIR


def _target_root(seams: Seams) -> Path:
    """The cache table's root: the helper's own env var when the caller
    set it, else the config default (D12)."""
    override = seams.env.get("TASKBOARD_TARGET_ROOT")
    return Path(override) if override else TARGET_ROOT


def _wt_lanes(seams: Seams) -> list[tuple[WorktreeFacts, WorktreeClass]]:
    """collect + classify over the injected seams (design §9's table)."""
    facts = collect(
        _main_checkout(seams),
        parent=None,
        git=seams.runner,
        gh=_gh_client(seams),
        proc_root=Path("/proc"),
        leases_home=harness_home(seams.env),
    )
    now = seams.clock.now()
    return [(fact, classify(fact, now=now, grace_hours=WORKTREE_GRACE_HOURS)) for fact in facts]


def _wt_status_output(seams: Seams) -> VerbOutput:
    lanes = _wt_lanes(seams)
    return VerbOutput(
        json_payload={
            "count": len(lanes),
            "worktrees": [status_row_document(fact, cls) for fact, cls in lanes],
        },
        headers=STATUS_HEADERS,
        rows=status_table_rows(lanes),
    )


def _run_wt_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    if flags.get("watch") is True:
        # D18: the loop's frames render plain (no colour/ascii switches
        # reach a running frame); it ends only through the sleeper.
        frames: list[VerbOutput] = []

        def _collect() -> VerbOutput:
            return _wt_status_output(seams)

        def _render(output: VerbOutput) -> None:
            frames.append(output)
            frame = render_table(output.headers, output.rows, ascii_mode=False, colour=False)
            sys.stdout.write(frame)

        watch(
            _collect,
            _render,
            interval_seconds=STATUS_WATCH_SECONDS,
            sleeper=seams.sleeper,
            ticks=None,
        )
        return frames[-1] if frames else _collect()
    return _wt_status_output(seams)


def _run_wt_create(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    main = _main_checkout(seams)
    created = create(
        main,
        _required_str(flags, "branch"),
        parent=main.parent,
        runner=seams.runner,
        leases_home=harness_home(seams.env),
        clock=seams.clock,
        store=EventStore(home=harness_home(seams.env)),
        scratch_dir=_doctor_scratch(seams),
        resume=flags.get("resume") is True,
    )
    return VerbOutput(
        json_payload={
            "path": str(created.path),
            "branch": created.branch,
            "head": created.head,
            "target_dir": str(created.target_dir),
        },
        headers=("field", "value"),
        rows=(
            ("path", str(created.path)),
            ("branch", created.branch),
            ("head", created.head),
            ("target-dir", str(created.target_dir)),
        ),
    )


def _run_wt_prewarm(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    outcome = prewarm(
        _main_checkout(seams),
        _required_str(flags, "branch"),
        runner=seams.runner,
        clock=seams.clock,
        store=EventStore(home=harness_home(seams.env)),
    )
    if isinstance(outcome, Warmed):
        return VerbOutput(
            json_payload={"outcome": "warmed", "seconds": outcome.seconds},
            headers=("outcome", "seconds"),
            rows=(("warmed", str(outcome.seconds)),),
        )
    if isinstance(outcome, AlreadyWarm):
        return VerbOutput(
            json_payload={"outcome": "already_warm"},
            headers=("outcome", "seconds"),
            rows=(("already-warm", "-"),),
        )
    if isinstance(outcome, GateTimeout):
        # D17: the budget verdict rides the contract's pending slot.
        return VerbOutput(
            json_payload={"outcome": "gate_timeout", "elapsed": outcome.elapsed},
            headers=("outcome", "seconds"),
            rows=(("gate-timeout", str(outcome.elapsed)),),
            exit_code=int(ExitCode.PENDING),
        )
    return VerbOutput(
        json_payload={"outcome": "build_failed"},
        headers=("outcome", "seconds"),
        rows=(("build-failed", "-"),),
        exit_code=int(ExitCode.RED),
    )


def _run_wt_teardown(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    main = _main_checkout(seams)
    pr_value = flags.get("pr")
    removed = teardown(
        main,
        Path(_required_str(flags, "path")),
        parent=main.parent,
        runner=seams.runner,
        leases_home=harness_home(seams.env),
        proc_root=Path("/proc"),
        store=EventStore(home=harness_home(seams.env)),
        clock=seams.clock,
        force=flags.get("force") is True,
        reason=_optional_str(flags, "reason"),
        delete_branch=flags.get("delete_branch") is True,
        pr=pr_value if isinstance(pr_value, int) else None,
    )
    return VerbOutput(
        json_payload={
            "path": str(removed.path),
            "branch": removed.branch,
            "deleted_branch": removed.deleted_branch,
        },
        headers=("path", "branch", "branch-deleted"),
        rows=(
            (
                str(removed.path),
                removed.branch or "-",
                "yes" if removed.deleted_branch else "no",
            ),
        ),
    )


def _prune_output(
    before: list[tuple[WorktreeFacts, WorktreeClass]],
    after: list[tuple[WorktreeFacts, WorktreeClass]] | None,
) -> VerbOutput:
    lanes_document = {
        "count": len(before),
        "worktrees": [status_row_document(fact, cls) for fact, cls in before],
    }
    if after is None:
        return VerbOutput(
            json_payload=lanes_document,
            headers=PRUNE_HEADERS,
            rows=prune_table_rows(before),
        )
    return VerbOutput(
        json_payload={
            "before": lanes_document,
            "after": {
                "count": len(after),
                "worktrees": [status_row_document(fact, cls) for fact, cls in after],
            },
        },
        headers=PRUNE_HEADERS,
        rows=prune_table_rows(before),
        extra_tables=((PRUNE_HEADERS, prune_table_rows(after)),),
    )


def _run_wt_prune(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    before = _wt_lanes(seams)
    if flags.get("apply") is True:
        # The doctor is the only sanctioned bulk tool (D20): its floor
        # refusal propagates before any rendering.
        doctor_check(_main_checkout(seams), seams.runner, _doctor_scratch(seams))
        return _prune_output(before, _wt_lanes(seams))
    return _prune_output(before, None)


def _cache_output(
    seams: Seams,
    before: list[TargetDirRow],
    after: list[TargetDirRow] | None,
) -> VerbOutput:
    rows_document = {
        "target_root": str(_target_root(seams)),
        "dirs": [cache_row_document(row) for row in before],
    }
    if after is None:
        return VerbOutput(
            json_payload=rows_document,
            headers=CACHE_HEADERS,
            rows=cache_table_rows(before),
        )
    return VerbOutput(
        json_payload={
            "before": rows_document,
            "after": {
                "target_root": str(_target_root(seams)),
                "dirs": [cache_row_document(row) for row in after],
            },
        },
        headers=CACHE_HEADERS,
        rows=cache_table_rows(before),
        extra_tables=((CACHE_HEADERS, cache_table_rows(after)),),
    )


def _cache_lanes(seams: Seams) -> list[TargetDirRow]:
    return collect_cache_status(
        _main_checkout(seams),
        _target_root(seams),
        seams.runner,
        [fact for fact, _cls in _wt_lanes(seams)],
    )


def _run_cache_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    return _cache_output(seams, _cache_lanes(seams), None)


def _run_cache_prune(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    before = _cache_lanes(seams)
    if flags.get("apply") is True:
        cache_prune_apply(_main_checkout(seams), seams.runner, _doctor_scratch(seams))
        return _cache_output(seams, before, _cache_lanes(seams))
    return _cache_output(seams, before, None)


def _gate_document(status: GateStatus) -> dict[str, object]:
    return {
        "lock": status.lock,
        "lock_path": status.lock_path,
        "mem_available_mib": status.mem_available_mib,
        "floor_mib": status.floor_mib,
        "queue": list(status.queue_lines),
    }


def _run_gates_status(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    composed = gates_status(_main_checkout(seams), seams.runner)
    rows: list[tuple[str, ...]] = []
    for name, status in composed.items():
        rows.append(
            (
                name.replace("_", "-"),
                status.lock,
                str(status.mem_available_mib) if status.mem_available_mib is not None else "-",
                str(status.floor_mib) if status.floor_mib is not None else "-",
                str(len(status.queue_lines)),
            )
        )
    return VerbOutput(
        json_payload={
            "memory_gate": _gate_document(composed["memory_gate"]),
            "quality_gates": _gate_document(composed["quality_gates"]),
        },
        headers=("gate", "lock", "mem-mib", "floor-mib", "queued"),
        rows=tuple(rows),
    )


#: The chunk-4 verbs (D4's wiring table; D21's schema strings).
VERBS_WT: dict[tuple[str, str], VerbSpec] = {
    ("wt", "status"): VerbSpec(
        noun="wt",
        verb="status",
        schema="harness/wt/status",
        flags=(FlagSpec(name="--watch", dest="watch", action="store_true", default=False),),
        run=_run_wt_status,
    ),
    ("wt", "create"): VerbSpec(
        noun="wt",
        verb="create",
        schema="harness/wt/create",
        flags=(
            FlagSpec(name="--branch", dest="branch"),
            FlagSpec(name="--resume", dest="resume", action="store_true", default=False),
        ),
        run=_run_wt_create,
    ),
    ("wt", "prewarm"): VerbSpec(
        noun="wt",
        verb="prewarm",
        schema="harness/wt/prewarm",
        flags=(FlagSpec(name="--branch", dest="branch"),),
        run=_run_wt_prewarm,
    ),
    ("wt", "teardown"): VerbSpec(
        noun="wt",
        verb="teardown",
        schema="harness/wt/teardown",
        flags=(
            FlagSpec(name="--path", dest="path"),
            FlagSpec(name="--force", dest="force", action="store_true", default=False),
            FlagSpec(name="--reason", dest="reason"),
            FlagSpec(
                name="--delete-branch", dest="delete_branch", action="store_true", default=False
            ),
            FlagSpec(name="--pr", dest="pr", type=int),
        ),
        run=_run_wt_teardown,
    ),
    ("wt", "prune"): VerbSpec(
        noun="wt",
        verb="prune",
        schema="harness/wt/prune",
        flags=(FlagSpec(name="--apply", dest="apply", action="store_true", default=False),),
        run=_run_wt_prune,
    ),
    ("cache", "status"): VerbSpec(
        noun="cache",
        verb="status",
        schema="harness/cache/status",
        flags=(),
        run=_run_cache_status,
    ),
    ("cache", "prune"): VerbSpec(
        noun="cache",
        verb="prune",
        schema="harness/cache/prune",
        flags=(FlagSpec(name="--apply", dest="apply", action="store_true", default=False),),
        run=_run_cache_prune,
    ),
    ("gates", "status"): VerbSpec(
        noun="gates",
        verb="status",
        schema="harness/gates/status",
        flags=(),
        run=_run_gates_status,
    ),
}

#: The declarative verb table (D4) — chunk 1's three foundation verbs.
_VERBS_FOUNDATION: dict[tuple[str, str], VerbSpec] = {
    ("version", ""): VerbSpec(
        noun="version",
        verb="",
        schema="harness/version",
        flags=(),
        run=_run_version,
    ),
    ("log", "show"): VerbSpec(
        noun="log",
        verb="show",
        schema="harness/log/show",
        flags=(_RUN_FLAG,),
        run=_run_log_show,
    ),
    ("log", "tail"): VerbSpec(
        noun="log",
        verb="tail",
        schema="harness/log/tail",
        flags=(_COUNT_FLAG,),
        run=_run_log_tail,
    ),
}

#: The chunk-6 commit verbs (D14's wiring table).
VERBS_COMMIT: dict[tuple[str, str], VerbSpec] = {
    ("commit", "lint"): VerbSpec(
        noun="commit",
        verb="lint",
        schema="harness/commit/lint",
        flags=(
            FlagSpec(name="--message-file", dest="message_file"),
            FlagSpec(name="--range", dest="range"),
        ),
        run=_run_commit_lint,
    ),
    ("commit", "make"): VerbSpec(
        noun="commit",
        verb="make",
        schema="harness/commit/make",
        flags=(
            FlagSpec(name="--message-file", dest="message_file"),
            FlagSpec(name="--all", dest="all", action="store_true", default=False),
        ),
        run=_run_commit_make,
        positionals=(PositionalSpec(name="paths", remainder=True),),
    ),
}

#: The chunk-7 verbs (D16's wiring table).
VERBS_LLM: dict[tuple[str, str], VerbSpec] = {
    ("llm", "probe"): VerbSpec(
        noun="llm",
        verb="probe",
        schema="harness/llm/probe",
        flags=(
            FlagSpec(name="--out", dest="out"),
            FlagSpec(name="--config", dest="config"),
        ),
        run=_run_llm_probe,
    ),
    ("plan", "propose"): VerbSpec(
        noun="plan",
        verb="propose",
        schema="harness/plan/propose",
        flags=(
            FlagSpec(name="--top", dest="top", type=int, default=PROPOSE_TOP_DEFAULT),
            FlagSpec(name="--out", dest="out"),
            FlagSpec(name="--now", dest="now"),
        ),
        run=_run_plan_propose,
    ),
    ("prompt", "build"): VerbSpec(
        noun="prompt",
        verb="build",
        schema="harness/prompt/build",
        flags=(
            FlagSpec(name="--plan", dest="plan"),
            FlagSpec(name="--chunk", dest="chunk", type=int),
            FlagSpec(name="--stage", dest="stage", type=int),
            FlagSpec(name="--evidence-file", dest="evidence_file"),
            FlagSpec(name="--landed-file", dest="landed_file"),
            FlagSpec(name="--bundle-file", dest="bundle_file"),
            FlagSpec(name="--log", dest="log", action="store_true", default=False),
        ),
        run=_run_prompt_build,
    ),
    ("prompt", "parse-report"): VerbSpec(
        noun="prompt",
        verb="parse-report",
        schema="harness/prompt/parse-report",
        flags=(FlagSpec(name="--file", dest="file"),),
        run=_run_prompt_parse_report,
    ),
}


def _run_enforce_check(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    """The PreToolUse decision (design §14, ruling Q5; stage-1 plan D1).

    Exit contract note: the HOOK protocol owns the code — deny is 2
    (ZCode maps a PreToolUse hook's exit 2 to ``permissionDecision:
    "deny"``), deliberately colliding with this CLI's PENDING slot
    because the caller is ZCode's hook runner, not a CLI consumer. The
    deny reason goes to stderr (the hook consumer reads stderr first);
    it names the verdict only — the payload is never echoed (§16)."""
    payload_file = flags.get("payload_file")
    try:
        if isinstance(payload_file, str) and payload_file:
            text = Path(payload_file).read_text(encoding="utf-8")
        else:
            text = sys.stdin.read()
    except OSError as error:
        raise Tooling(f"payload unreadable ({type(error).__name__})") from error
    parsed = parse_payload(text)
    if isinstance(parsed, PayloadError):
        raise parsed
    verdict = decide(parsed)
    if isinstance(verdict, Denied):
        sys.stderr.write(
            f"[enforce] denied: {verdict.rule.value} — the invoked program is on the deny list\n"
        )
        return VerbOutput(
            json_payload={"verdict": "Denied", "rule": verdict.rule.value},
            headers=(),
            rows=(),
            raw_text="",
            exit_code=HOOK_DENY_EXIT,
        )
    return VerbOutput(
        json_payload={"verdict": "Allowed"},
        headers=(),
        rows=(),
        raw_text="",
        exit_code=int(ExitCode.OK),
    )


#: The chunk-11 enforcement verb (D1's wiring): ``--payload-file`` is
#: the test and dry-run seam; stdin is the hook's real input.
VERBS_ENFORCE: dict[tuple[str, str], VerbSpec] = {
    ("enforce", "check"): VerbSpec(
        noun="enforce",
        verb="check",
        schema="harness/enforce/check",
        flags=(FlagSpec(name="--payload-file", dest="payload_file"),),
        run=_run_enforce_check,
    ),
}

#: The whole surface: foundation plus the chunk-2 gh verbs, chunk 3's
#: store verbs, chunk 4's worktree/cache/gates verbs, the chunk-6
#: commit verbs, the chunk-5 pr verbs, the chunk-7 llm/plan/prompt
#: verbs, chunk 10's git verbs, chunk 8's dispatch verbs, chunk 9's
#: usage and status-view verbs, and chunk 11's enforcement verb.
VERBS: dict[tuple[str, str], VerbSpec] = {
    **_VERBS_FOUNDATION,
    **VERBS_GH,
    **VERBS_COMMIT,
    **VERBS_PR,
    **VERBS_WT,
    **VERBS_LLM,
    **VERBS_ENFORCE,
    **VERBS_GIT,
    **VERBS_DISPATCH,
    **VERBS_USAGE,
    **VERBS_STATUS,
    **VERBS_QUEUE,
}


class _Parser(argparse.ArgumentParser):
    """ArgumentParser whose usage errors follow the exit-code contract."""

    def error(self, message: str) -> NoReturn:
        # argparse's own exit 2 would conflate usage with "pending";
        # the contract owns this slot: usage is 4.
        raise Usage


def _build_parser() -> _Parser:
    parser = _Parser(prog="harness")
    parser.add_argument("--json", action="store_true", default=False)
    parser.add_argument("--ascii", action="store_true", default=False)
    parser.add_argument("--no-color", action="store_true", default=False)
    subparsers = parser.add_subparsers(dest="noun", required=True, metavar="<noun>")
    by_noun: dict[str, list[VerbSpec]] = {}
    for spec in VERBS.values():
        by_noun.setdefault(spec.noun, []).append(spec)
    for noun, specs in by_noun.items():
        noun_parser = subparsers.add_parser(noun)
        if specs[0].verb == "":
            for flag in specs[0].flags:
                noun_parser.add_argument(
                    flag.name, dest=flag.dest, default=flag.default, type=flag.type
                )
        else:
            verb_subparsers = noun_parser.add_subparsers(
                dest="verb", required=True, metavar="<verb>"
            )
            for spec in specs:
                verb_parser = verb_subparsers.add_parser(spec.verb)
                for flag in spec.flags:
                    if flag.action is None:
                        verb_parser.add_argument(
                            flag.name, dest=flag.dest, default=flag.default, type=flag.type
                        )
                    else:
                        verb_parser.add_argument(
                            flag.name,
                            dest=flag.dest,
                            action=flag.action,
                            default=flag.default,
                        )
                for positional in spec.positionals:
                    if positional.remainder:
                        verb_parser.add_argument(
                            positional.name, type=positional.type, nargs=argparse.REMAINDER
                        )
                    elif positional.optional:
                        verb_parser.add_argument(
                            positional.name, type=positional.type, nargs="?", default=None
                        )
                    else:
                        verb_parser.add_argument(positional.name, type=positional.type)
    return parser


@dataclass(frozen=True)
class Options:
    """The resolved tri-mode switches of one invocation."""

    json_mode: bool
    ascii: bool
    colour: bool


def _default_seams() -> Seams:
    return Seams(
        runner=RealRunner(),
        env=os.environ,
        isatty=sys.stdout.isatty(),
    )


def _emit(output: VerbOutput, schema: str, options: Options) -> int:
    if options.json_mode:
        sys.stdout.write(render_json(schema, dict(output.json_payload)))
    elif output.raw_text is not None:
        sys.stdout.write(output.raw_text)
    else:
        sys.stdout.write(
            render_table(
                output.headers,
                output.rows,
                ascii_mode=options.ascii,
                colour=options.colour,
            )
        )
        for headers, rows in output.extra_tables:
            extra = render_table(headers, rows, ascii_mode=options.ascii, colour=options.colour)
            sys.stdout.write(extra)
    return output.exit_code


def _emit_error(schema: str, error: HarnessError, options: Options) -> int:
    if options.json_mode:
        sys.stdout.write(json.dumps(error_document(schema, error)) + "\n")
    else:
        sys.stderr.write(f"{type(error).__name__}\n")
    return exit_code_for(error)


def main(argv: Sequence[str] | None = None, *, seams: Seams | None = None) -> int:
    """Parse, wire, render — the whole of the CLI's logic."""
    schema = "harness/usage"
    options = Options(json_mode=False, ascii=False, colour=False)
    try:
        args = _build_parser().parse_args(list(argv) if argv is not None else None)
        resolved = seams if seams is not None else _default_seams()
        options = Options(
            json_mode=bool(args.json),
            ascii=bool(args.ascii),
            colour=(not bool(args.no_color)) and colour_enabled(resolved.isatty, resolved.env),
        )
        spec = VERBS[(str(args.noun), str(getattr(args, "verb", "") or ""))]
        schema = spec.schema
        flags: dict[str, object] = {
            flag.dest: getattr(args, flag.dest, flag.default) for flag in spec.flags
        }
        for positional in spec.positionals:
            flags[positional.name] = getattr(args, positional.name, None)
        output = spec.run(resolved, flags)
    except HarnessError as error:
        return _emit_error(schema, error, options)
    return _emit(output, schema, options)
