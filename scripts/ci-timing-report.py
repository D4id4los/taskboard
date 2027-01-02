#!/usr/bin/env python3
"""CI timing report: the CI cycle-time plan's §1 method, repeatable.

Phase 4 item 1 of the CI cycle-time strategy plan
(``.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md`` §6 —
"hold the line"): the PR lane's wall-clock p50 is measured on the
lane-watch cadence (weekly, ``.github/workflows/lane-watch.yml``) and a
standing issue is commented on when it exceeds 15 minutes two weeks
running. The plan's §1 measured by hand once; this script is the same
method over and over, so the number that drove the strategy stays
visible after it lands.

Method (the plan's §1): ``gh run list`` over the ``CI`` workflow's
``pull_request`` runs (the PR lane) and its ``push`` runs on ``main``
(the post-merge authority), then ``gh api …/actions/runs/<id>/jobs``
for the newest ``--jobs-limit`` in-window completed runs of each event
— the queue delay is a job's start minus its run's creation; a job's run
time is its completed minus started. (Two weeks carry several hundred
PR runs — 570 on 2027-01-02 — so the wall clock reads the whole listing
and the job-level columns read a sample, the newest runs first;
``sampled`` in a row says how many.) Runs are grouped by lane and ISO week (Monday start)
inside the window — the last ``--weeks`` COMPLETE ISO weeks plus the
current partial one, which is reported but never judged. A week's wall
clock is the p50 and p90 over its COMPLETED runs, its red count over
the completed ones (the PR lane's red rate is the fix-up loop's load),
its queue delay and per-job medians over the jobs of those runs.
Percentiles are nearest-rank (the sorted value at
``ceil(q * n) - 1``): no interpolation, reproducible by hand.

Verdict (typed rows, one per lane: ``<lane> <verdict> <reason>``):
  slow         — the lane's wall p50 exceeds --threshold-minutes in
                 EVERY one of the last --weeks complete weeks.
  ok           — every one of them has data and at least one is under.
  insufficient — a complete week in the window has no completed run.
A lane without a single run in the window has no row (nothing to
judge) — the wrapper treats a missing row as "not slow".

Exit codes (never conflate "under threshold" with "could not check"):
  0 — report delivered; with --verdict-out always (slow verdicts are
      recorded in the file so the weekly job stays green, #1737's law)
  1 — without --verdict-out: a lane is slow (the by-hand signal)
  2 — tooling: gh missing, a failing gh call, wire drift
The script NEVER comments: the lane-watch.yml wrapper owns the
search-first comment and consumes the verdict rows.

Usage:
  scripts/ci-timing-report.py                        the last two complete weeks, markdown
  scripts/ci-timing-report.py --json --out <file>    the document, also written
  scripts/ci-timing-report.py --verdict-out <file>   verdict rows, exit 0 on slow
  scripts/ci-timing-report.py --self-test            the fixture cases
Env seams (tests only): GH (gh binary override), CI_TIMING_BACKOFF
(the retry sleep base in seconds; 0 in the fixture test).
"""

from __future__ import annotations

import argparse
import json
import math
import os
import subprocess
import sys
import time
from collections import defaultdict
from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from pathlib import Path

REPOSITORY_SLUG = "D4id4los/taskboard"
SCHEMA = "ci/timing-report"
RUN_FIELDS = (
    "databaseId",
    "createdAt",
    "updatedAt",
    "status",
    "conclusion",
    "headBranch",
    "event",
)
LANES = ("pr", "main")


class Tooling(Exception):
    """The could-not-check class (exit 2): gh missing or failing, wire
    drift. Never a verdict."""


# --- the pure core: parsed JSON in, a report out; no clock, no gh ---


def parse_instant(text: object, *, what: str) -> datetime:
    """GitHub's RFC3339 wire form (``…Z``); an aware UTC datetime or a
    typed tooling error — a naive or unparseable cell is wire drift."""
    if not isinstance(text, str) or not text:
        raise Tooling(f"{what} is not a string")
    try:
        instant = datetime.fromisoformat(text.replace("Z", "+00:00"))
    except ValueError as error:
        raise Tooling(f"{what} does not parse") from error
    if instant.tzinfo is None:
        raise Tooling(f"{what} carries no zone")
    return instant.astimezone(timezone.utc)


def week_key(instant: datetime) -> str:
    """The ISO week (Monday start) of an instant: ``2027-W01``."""
    year, week, _ = instant.isocalendar()
    return f"{year}-W{week:02d}"


def monday_of(instant: datetime) -> datetime:
    """The midnight (UTC) of the ISO week's Monday that contains the
    instant."""
    return (
        instant.astimezone(timezone.utc) - timedelta(days=instant.isoweekday() - 1)
    ).replace(hour=0, minute=0, second=0, microsecond=0)


def judged_weeks(now: datetime, weeks: int) -> list[str]:
    """The last ``weeks`` COMPLETE ISO weeks before ``now``'s week,
    oldest first."""
    monday = monday_of(now)
    return [week_key(monday - timedelta(days=7 * back)) for back in range(weeks, 0, -1)]


def window_start(now: datetime, weeks: int) -> datetime:
    """The window opens at the Monday that begins the oldest judged
    week."""
    return monday_of(now) - timedelta(days=7 * weeks)


def lane_of(run: dict[str, object]) -> str | None:
    """``pr`` for a pull_request run, ``main`` for a push run on main,
    ``None`` for anything else (workflow_dispatch, a branch push)."""
    event = run.get("event")
    if event == "pull_request":
        return "pr"
    if event == "push" and run.get("headBranch") == "main":
        return "main"
    return None


def percentile(values: list[float], q: float) -> float | None:
    """Nearest-rank: the sorted value at ``ceil(q * n) - 1``; ``None``
    on an empty series."""
    if not values:
        return None
    ordered = sorted(values)
    return ordered[max(0, math.ceil(q * len(ordered)) - 1)]


def minutes(start: datetime, end: datetime) -> float:
    return (end - start).total_seconds() / 60.0


def _run_of(raw: object) -> dict[str, object]:
    if not isinstance(raw, dict):
        raise Tooling("a run row is not an object")
    for name in RUN_FIELDS:
        if name not in raw:
            raise Tooling(f"a run row misses {name}")
    return raw


def _jobs_of(raw: object) -> list[dict[str, object]]:
    if not isinstance(raw, list):
        raise Tooling("a jobs document is not a list")
    return [job for job in raw if isinstance(job, dict)]


@dataclass(frozen=True)
class WeekRow:
    lane: str
    week: str
    runs: int
    green: int
    red: int  # completed and not success
    wall_p50: float | None
    wall_p90: float | None
    queue_p50: float | None
    queue_max: float | None
    slowest_job: str | None
    slowest_job_minutes: float | None
    sampled: int  # completed runs whose jobs were read (the job-level columns' base)


@dataclass
class Report:
    schema: str
    v: int
    workflow: str
    since: str
    until: str
    weeks: int
    threshold_minutes: float
    rows: list[WeekRow] = field(default_factory=list)
    verdicts: dict[str, str] = field(default_factory=dict)
    reasons: dict[str, str] = field(default_factory=dict)

    def document(self) -> dict[str, object]:
        return {
            "schema": self.schema,
            "v": self.v,
            "workflow": self.workflow,
            "since": self.since,
            "until": self.until,
            "weeks": self.weeks,
            "threshold_minutes": self.threshold_minutes,
            "rows": [dict(row.__dict__) for row in self.rows],
            "verdicts": dict(self.verdicts),
            "reasons": dict(self.reasons),
        }

    def markdown(self) -> str:
        def num(value: float | None) -> str:
            return "–" if value is None else f"{value:.1f}"

        out = [
            f"# CI timing — {self.since} → {self.until} ({self.workflow})",
            "",
            "| lane | week | runs | green | red | wall p50 | wall p90 | sampled | queue p50 | queue max | slowest job (median) |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|",
        ]
        for row in self.rows:
            job = (
                "–"
                if row.slowest_job is None
                else f"{row.slowest_job} {num(row.slowest_job_minutes)}"
            )
            out.append(
                f"| {row.lane} | {row.week} | {row.runs} | {row.green} | {row.red} | {num(row.wall_p50)} | "
                f"{num(row.wall_p90)} | {row.sampled} | {num(row.queue_p50)} | {num(row.queue_max)} | {job} |"
            )
        out.append("")
        for lane in LANES:
            if lane in self.verdicts:
                out.append(f"- {lane}: {self.verdicts[lane]} ({self.reasons[lane]})")
        return "\n".join(out) + "\n"

    def verdict_lines(self) -> list[str]:
        return [
            f"{lane} {self.verdicts[lane]} {self.reasons[lane]}"
            for lane in LANES
            if lane in self.verdicts
        ]


def _week_row(
    lane: str,
    week: str,
    members: list[tuple[dict[str, object], list[dict[str, object]]]],
) -> WeekRow:
    walls: list[float] = []
    green = 0
    queue: list[float] = []
    job_minutes: dict[str, list[float]] = defaultdict(list)
    for run, jobs in members:
        if run["status"] != "completed":
            continue
        created = parse_instant(run["createdAt"], what="createdAt")
        updated = parse_instant(run["updatedAt"], what="updatedAt")
        walls.append(minutes(created, updated))
        if run["conclusion"] == "success":
            green += 1
        for job in jobs:
            name = job.get("name")
            started = (
                parse_instant(job.get("started_at"), what="started_at")
                if job.get("started_at")
                else None
            )
            completed = (
                parse_instant(job.get("completed_at"), what="completed_at")
                if job.get("completed_at")
                else None
            )
            if started is not None:
                queue.append(max(0.0, minutes(created, started)))
            if started is not None and completed is not None and isinstance(name, str):
                job_minutes[name].append(minutes(started, completed))
    medians = {name: percentile(values, 0.5) for name, values in job_minutes.items()}
    slowest = max(medians, key=medians.__getitem__) if medians else None
    return WeekRow(
        lane=lane,
        week=week,
        runs=len(members),
        green=green,
        red=len(walls) - green,
        wall_p50=percentile(walls, 0.5),
        wall_p90=percentile(walls, 0.9),
        queue_p50=percentile(queue, 0.5),
        queue_max=max(queue) if queue else None,
        slowest_job=slowest,
        slowest_job_minutes=medians[slowest] if slowest else None,
        sampled=sum(
            1 for run, jobs in members if run["status"] == "completed" and jobs
        ),
    )


def summarize(
    runs: list[object],
    jobs_by_run: dict[int, list[object]],
    *,
    now: datetime,
    weeks: int,
    threshold_minutes: float,
    workflow: str = "ci.yml",
) -> Report:
    """The whole method over parsed wire documents: every run inside
    the window, grouped by lane and ISO week, with the verdicts over
    the complete weeks."""
    now = now.astimezone(timezone.utc)
    since = window_start(now, weeks)
    report = Report(
        schema=SCHEMA,
        v=1,
        workflow=workflow,
        since=since.date().isoformat(),
        until=now.date().isoformat(),
        weeks=weeks,
        threshold_minutes=threshold_minutes,
    )
    grouped: dict[
        tuple[str, str], list[tuple[dict[str, object], list[dict[str, object]]]]
    ] = defaultdict(list)
    for raw in runs:
        run = _run_of(raw)
        lane = lane_of(run)
        if lane is None:
            continue
        created = parse_instant(run["createdAt"], what="createdAt")
        if since <= created < now:
            run_id = int(run["databaseId"])
            grouped[(lane, week_key(created))].append(
                (run, _jobs_of(jobs_by_run.get(run_id, [])))
            )

    def week_order(key: str) -> tuple[int, int]:
        year, week = key.split("-W")
        return (int(year), int(week))

    for (lane, week), members in sorted(
        grouped.items(), key=lambda item: (item[0][0], week_order(item[0][1]))
    ):
        report.rows.append(_week_row(lane, week, members))

    judged = judged_weeks(now, weeks)
    for lane in LANES:
        p50 = {row.week: row.wall_p50 for row in report.rows if row.lane == lane}
        if not any(week in p50 for week in judged):
            continue  # nothing to judge
        series = [p50.get(week) for week in judged]
        if any(value is None for value in series):
            report.verdicts[lane] = "insufficient"
            report.reasons[lane] = "a complete week in the window has no completed run"
        elif all(value > threshold_minutes for value in series):
            report.verdicts[lane] = "slow"
            report.reasons[lane] = (
                f"wall p50 above {threshold_minutes:g} min {weeks} weeks running"
            )
        else:
            report.verdicts[lane] = "ok"
            report.reasons[lane] = (
                f"wall p50 at or under {threshold_minutes:g} min in at least one week"
            )
    return report


# --- the gh reads (every call a list; GH overridable for the tests) ---


GH_ATTEMPTS = 3
GH_BACKOFF_SECONDS = 1.0  # doubled per attempt; CI_TIMING_BACKOFF=0 in the tests


def gh_call(argv: list[str], *, env: dict[str, str]) -> bytes:
    """One gh child, retried ``GH_ATTEMPTS`` times at most: a weekly
    read that dies of one dial timeout (observed three times in 400
    reads on 2027-01-02) would otherwise cost a week of visibility. The
    backoff is a plain sleep — this script has no injected clock (it is
    a by-hand and CI tool, not a tested component)."""
    gh = env.get("GH", "gh")
    backoff = float(env.get("CI_TIMING_BACKOFF", GH_BACKOFF_SECONDS))
    for attempt in range(GH_ATTEMPTS):
        try:
            done = subprocess.run(
                [gh, *argv], capture_output=True, check=False, env=env
            )
        except OSError as error:
            raise Tooling(f"{gh} did not run") from error
        if done.returncode == 0:
            return done.stdout
        if attempt + 1 < GH_ATTEMPTS:
            time.sleep(backoff * (2**attempt))
    # The child's first stderr line rides along (bounded): it names
    # the run or the HTTP status a by-hand reader needs.
    first = done.stderr.decode(errors="replace").strip().splitlines()[:1]
    detail = f": {first[0][:160]}" if first else ""
    raise Tooling(f"{gh} {argv[0]} exited {done.returncode}{detail}")


def fetch_runs(
    env: dict[str, str],
    *,
    slug: str,
    workflow: str,
    event: str,
    created: str,
    limit: int,
) -> list[object]:
    stdout = gh_call(
        [
            "run",
            "list",
            "--repo",
            slug,
            "--workflow",
            workflow,
            "--event",
            event,
            "--created",
            created,
            "--limit",
            str(limit),
            "--json",
            ",".join(RUN_FIELDS),
        ],
        env=env,
    )
    try:
        runs = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise Tooling("the run listing does not parse") from error
    if not isinstance(runs, list):
        raise Tooling("the run listing is not a list")
    return runs


def fetch_jobs(env: dict[str, str], *, slug: str, run_id: int) -> list[object]:
    stdout = gh_call(
        ["api", f"repos/{slug}/actions/runs/{run_id}/jobs?per_page=100"], env=env
    )
    try:
        document = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise Tooling("the jobs document does not parse") from error
    # The jobs endpoint answers {"total_count": n, "jobs": [...]}; a
    # document without a jobs list is wire drift.
    if not isinstance(document, dict) or not isinstance(document.get("jobs"), list):
        raise Tooling("the jobs document carries no jobs list")
    return _jobs_of(document["jobs"])


def build_report(
    env: dict[str, str],
    *,
    now: datetime,
    weeks: int,
    threshold_minutes: float,
    slug: str,
    workflow: str,
    limit: int,
    jobs_limit: int,
) -> Report:
    """The live path: the listings of both events, then the newest
    ``jobs_limit`` in-window completed runs' jobs per event, then the
    pure summary."""
    now = now.astimezone(timezone.utc)
    since = window_start(now, weeks)
    runs: list[object] = []
    for event in ("pull_request", "push"):
        runs.extend(
            fetch_runs(
                env,
                slug=slug,
                workflow=workflow,
                event=event,
                created=f">={since.date().isoformat()}",
                limit=limit,
            )
        )
    jobs: dict[int, list[object]] = {}
    for event in ("pull_request", "push"):
        # The listing is newest first: the sample is the newest
        # in-window completed runs of the event, at most jobs_limit.
        sampled = 0
        for raw in runs:
            run = _run_of(raw)
            if (
                run.get("event") != event
                or lane_of(run) is None
                or run["status"] != "completed"
            ):
                continue
            created = parse_instant(run["createdAt"], what="createdAt")
            if not (since <= created < now):
                continue
            if sampled >= jobs_limit:
                break
            run_id = int(run["databaseId"])
            jobs[run_id] = fetch_jobs(env, slug=slug, run_id=run_id)
            sampled += 1
    return summarize(
        runs,
        jobs,
        now=now,
        weeks=weeks,
        threshold_minutes=threshold_minutes,
        workflow=workflow,
    )


# --- the self-test over fixtures (typed outcomes only) ---


def _fixture(
    now: datetime,
) -> tuple[list[dict[str, object]], dict[int, list[dict[str, object]]]]:
    """Two lanes × the two judged weeks: the PR lane slow both weeks
    (walls 20, 40, 60 → p50 40; then 18, 30, 90 → p50 30), ``main``
    under (8, 10, 12 → p50 10; 9, 11, 70 → p50 11); one queued run
    (never completed) and one push to a side branch (no lane) in the
    current partial week."""

    def stamp(instant: datetime) -> str:
        return instant.strftime("%Y-%m-%dT%H:%M:%SZ")

    def at(week_monday: datetime, day: int, minute: int) -> datetime:
        return (week_monday + timedelta(days=day)).replace(hour=12, minute=minute)

    def run(
        rid: int,
        event: str,
        created: datetime,
        wall: float,
        *,
        status: str = "completed",
        branch: str = "main",
    ) -> dict[str, object]:
        return {
            "databaseId": rid,
            "createdAt": stamp(created),
            "updatedAt": stamp(created + timedelta(minutes=wall)),
            "status": status,
            "conclusion": "success" if status == "completed" else "",
            "headBranch": branch,
            "event": event,
        }

    def job(
        name: str, created: datetime, delay: float, length: float
    ) -> dict[str, object]:
        started = created + timedelta(minutes=delay)
        return {
            "name": name,
            "started_at": stamp(started),
            "completed_at": stamp(started + timedelta(minutes=length)),
        }

    monday = monday_of(now)
    prev = monday - timedelta(days=14)  # the older judged week
    last = monday - timedelta(days=7)  # the younger judged week
    runs: list[dict[str, object]] = []
    jobs: dict[int, list[dict[str, object]]] = {}

    def pr_run(rid: int, created: datetime, wall: float, ci_delay: float) -> None:
        runs.append(run(rid, "pull_request", created, wall, branch=f"feat/{rid}"))
        jobs[rid] = [
            job("CI", created, ci_delay, 10.0),
            job("Lint", created, 3.0, 10.0),
        ]

    def main_run(rid: int, created: datetime, wall: float) -> None:
        runs.append(run(rid, "push", created, wall))
        jobs[rid] = [job("CI", created, wall / 3.0, wall / 2.0)]

    pr_run(1, at(prev, 1, 0), 20, 1.0)
    pr_run(2, at(prev, 2, 0), 40, 2.0)
    pr_run(3, at(prev, 3, 0), 60, 95.0)
    main_run(4, at(prev, 1, 30), 8)
    main_run(5, at(prev, 2, 30), 10)
    main_run(6, at(prev, 3, 30), 12)
    pr_run(7, at(last, 1, 0), 18, 1.0)
    pr_run(8, at(last, 2, 0), 30, 2.0)
    pr_run(9, at(last, 3, 0), 90, 80.0)
    main_run(10, at(last, 1, 30), 9)
    main_run(11, at(last, 2, 30), 11)
    main_run(12, at(last, 3, 30), 70)
    # The current partial week: a queued PR run (counted, never
    # completed) and a push to a side branch (no lane). Both sit on the
    # Monday itself so a `now` anywhere in the week keeps them inside.
    if now > monday + timedelta(hours=1):
        runs.append(
            run(
                13,
                "pull_request",
                monday + timedelta(minutes=30),
                0,
                status="queued",
                branch="feat/g",
            )
        )
        runs.append(run(14, "push", monday + timedelta(minutes=30), 5, branch="side"))
    return runs, jobs


def self_test() -> int:
    failures = 0

    def check(name: str, holds: bool) -> None:
        nonlocal failures
        if not holds:
            failures += 1
            print(f"FAIL: {name}")

    def refused(name: str, call) -> None:  # noqa: ANN001 — the self-test's local helper
        try:
            call()
            check(name, False)
        except Tooling:
            check(name, True)

    # A Wednesday inside ISO week 2026-W53: the judged weeks are
    # 2026-W51 and 2026-W52.
    now = datetime(2026, 12, 30, 6, 0, tzinfo=timezone.utc)
    check("fixture clock is a Wednesday", now.isoweekday() == 3)
    judged = judged_weeks(now, 2)
    check("judged weeks are the two complete ones", judged == ["2026-W51", "2026-W52"])
    check(
        "window opens at the older judged week's Monday",
        window_start(now, 2) == datetime(2026, 12, 14, tzinfo=timezone.utc),
    )

    runs, jobs = _fixture(now)
    report = summarize(runs, jobs, now=now, weeks=2, threshold_minutes=15.0)
    rows = {(row.lane, row.week): row for row in report.rows}
    older, younger = judged
    # Six rows at most: both lanes × the two judged weeks, plus the
    # partial week where a lane has a run (main has none here).
    check(
        "rows: both lanes × judged weeks",
        len(rows) == 5
        and ("pr", "2026-W53") in rows
        and ("main", "2026-W53") not in rows,
    )
    check("pr wall p50 nearest-rank (older)", rows[("pr", older)].wall_p50 == 40.0)
    check("pr wall p90 (older)", rows[("pr", older)].wall_p90 == 60.0)
    check("main wall p50 (older)", rows[("main", older)].wall_p50 == 10.0)
    check("main wall p50 (younger)", rows[("main", younger)].wall_p50 == 11.0)
    partial = rows[("pr", "2026-W53")]
    check(
        "queued run counted, not completed",
        partial.runs == 1 and partial.green == 0 and partial.wall_p50 is None,
    )
    check(
        "side-branch push has no row beyond pr",
        all(row.lane in LANES for row in report.rows),
    )
    # Six job starts over the older PR week (CI ×3, Lint ×3): the
    # delays sorted are 1, 2, 3, 3, 3, 95 → nearest-rank p50 is the third.
    check("queue p50 (older pr)", rows[("pr", older)].queue_p50 == 3.0)
    check("queue max (older pr)", rows[("pr", older)].queue_max == 95.0)
    check(
        "slowest job (older pr)",
        rows[("pr", older)].slowest_job == "CI"
        and rows[("pr", older)].slowest_job_minutes == 10.0,
    )
    check("verdict pr slow", report.verdicts.get("pr") == "slow")
    check("verdict main ok", report.verdicts.get("main") == "ok")
    check("the partial week is never judged", "2026-W53" not in judged)

    older_only = [
        run
        for run in runs
        if parse_instant(run["createdAt"], what="createdAt")
        < monday_of(now) - timedelta(days=7)
    ]
    short = summarize(older_only, jobs, now=now, weeks=2, threshold_minutes=15.0)
    check(
        "verdict insufficient when a judged week lacks runs",
        short.verdicts.get("pr") == "insufficient",
    )
    under = summarize(runs, jobs, now=now, weeks=2, threshold_minutes=45.0)
    check("verdict ok under a higher threshold", under.verdicts.get("pr") == "ok")
    empty = summarize([], {}, now=now, weeks=2, threshold_minutes=15.0)
    check(
        "no runs → no verdict rows",
        empty.verdicts == {} and empty.verdict_lines() == [],
    )
    document = report.document()
    check(
        "document schema",
        document["schema"] == SCHEMA
        and document["v"] == 1
        and len(document["rows"]) == 5,
    )
    check("markdown names the weeks", all(week in report.markdown() for week in judged))
    check(
        "verdict lines are typed rows",
        report.verdict_lines()
        == [
            "pr slow wall p50 above 15 min 2 weeks running",
            "main ok wall p50 at or under 15 min in at least one week",
        ],
    )
    check(
        "sampled counts the completed runs with jobs",
        rows[("pr", older)].sampled == 3 and partial.sampled == 0,
    )

    check("percentile empty", percentile([], 0.5) is None)
    check(
        "percentile nearest-rank",
        percentile([5, 1, 3, 2, 4], 0.5) == 3 and percentile([5, 1, 3, 2, 4], 0.9) == 5,
    )
    for bad, what in (
        ("2026-12-30T06:00:00", "naive"),
        ("yesterday", "words"),
        (7, "number"),
    ):
        refused(
            f"wire drift refused ({what})",
            lambda bad=bad: parse_instant(bad, what="createdAt"),
        )
    for bad_run in ({"databaseId": 1}, "text"):
        refused(
            "a malformed run row refused",
            lambda bad_run=bad_run: summarize(
                [bad_run], {}, now=now, weeks=2, threshold_minutes=15.0
            ),
        )
    refused(
        "a malformed jobs document refused",
        lambda: summarize(
            runs[:1], {1: "text"}, now=now, weeks=2, threshold_minutes=15.0
        ),
    )
    check(
        "gh missing is tooling",
        _raises_tooling(
            lambda: gh_call(["run", "list"], env={"GH": "/nonexistent/gh"})
        ),
    )

    print("self-test:" + ("FAIL" if failures else "ok"))
    return 1 if failures else 0


def _raises_tooling(call) -> bool:  # noqa: ANN001 — the self-test's local helper
    try:
        call()
    except Tooling:
        return True
    return False


# --- the CLI ---


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="The CI cycle-time plan's §1 method, repeatable."
    )
    parser.add_argument(
        "--self-test", action="store_true", help="run the fixture cases"
    )
    parser.add_argument(
        "--weeks", type=int, default=2, help="the complete ISO weeks judged (default 2)"
    )
    parser.add_argument(
        "--threshold-minutes",
        type=float,
        default=15.0,
        help="the wall p50 line (default 15)",
    )
    parser.add_argument(
        "--limit",
        type=int,
        default=1000,
        help="runs listed per event (the whole window)",
    )
    parser.add_argument(
        "--jobs-limit",
        type=int,
        default=100,
        help="runs per event whose jobs are read (newest first)",
    )
    parser.add_argument("--workflow", default="ci.yml")
    parser.add_argument("--repo", default=REPOSITORY_SLUG)
    parser.add_argument(
        "--now", help="the clock seam: the window ends here (ISO instant)"
    )
    parser.add_argument(
        "--json", action="store_true", help="the document instead of markdown"
    )
    parser.add_argument("--out", type=Path, help="also write the report here")
    parser.add_argument(
        "--verdict-out", type=Path, help="write verdict rows; exit 0 unless tooling"
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.weeks < 1:
        print("--weeks must be at least 1", file=sys.stderr)
        return 2
    try:
        now = (
            parse_instant(args.now, what="--now")
            if args.now
            else datetime.now(timezone.utc)
        )
        report = build_report(
            os.environ,
            now=now,
            weeks=args.weeks,
            threshold_minutes=args.threshold_minutes,
            slug=args.repo,
            workflow=args.workflow,
            limit=args.limit,
            jobs_limit=args.jobs_limit,
        )
    except Tooling as error:
        print(f"could not check: {error}", file=sys.stderr)
        return 2
    text = (
        json.dumps(report.document(), indent=2, sort_keys=True) + "\n"
        if args.json
        else report.markdown()
    )
    sys.stdout.write(text)
    if args.out is not None:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8")
    if args.verdict_out is not None:
        args.verdict_out.write_text(
            "".join(line + "\n" for line in report.verdict_lines()), encoding="utf-8"
        )
        return 0
    return 1 if "slow" in report.verdicts.values() else 0


if __name__ == "__main__":
    sys.exit(main())
