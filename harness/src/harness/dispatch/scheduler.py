"""The chunk scheduler (design §18 chunk 9, stage-1 chunk-9 plan D1-D3).

``dispatch run --all-ready`` runs each eligible chunk as a child
``dispatch run`` process; this module owns the launch loop: at most
``--max-parallel`` children in flight (bounded by MAX_LIVE_SESSIONS,
validated here and at the CLI) and STAGGER_SECONDS between consecutive
child starts — both on the injected clock, every wait through the
injected sleeper (P3: the harness waits; agents never do).

Readiness (D2's rule, dispatch-plan §10 covers item 1 verbatim): a
dependency is satisfied by a ``done`` run row in the ledger — any plan
sha, the plan file may have drifted — or by the dep branch holding a
MERGED PR. The PR fact is one list read per chunk without a DONE row,
ascending, once per invocation — the same fact marks the chunk itself
landed, so a landed chunk is never relaunched even when no ``--needs``
row names it a dependency (a chunk landed before the harness existed,
or on a ledger that lost its rows, is exactly that shape). A chunk is
eligible when every dependency is satisfied, the chunk itself is not
landed, and no non-terminal run row exists for it — a crashed
mid-flight run is ``dispatch resume``'s business and is reported
active, never adopted.

Each child re-enforces the box's own law through
``wait_for_admission`` — defense in depth, not double counting: the
child sees every live session ledger-wide (other dispatchers and the
suite slot included), which this loop cannot see from its own children.
The scheduler never reads ``/proc`` and never counts sessions itself;
its in-flight count is its children count (a run holds at most one
agent child at a time — the orchestrator's walk is strictly
sequential).
"""

from __future__ import annotations

import sqlite3
import subprocess
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Protocol

from harness.clock import Clock
from harness.config import MAX_LIVE_SESSIONS, SCHEDULER_POLL_SECONDS, STAGGER_SECONDS
from harness.dispatch.ledger import done_chunk_ids, live_run_chunk_ids
from harness.errors import Tooling, Usage
from harness.gh.client import GhClient
from harness.gh.pulls import branch_has_merged_pull
from harness.prompts.dispatch_plan import ParsedDispatchPlan, parse_dispatch_plan
from harness.sleep import Sleeper


@dataclass(frozen=True)
class SchedulerSeams:
    """Everything the scheduler acts through: injected, never
    constructed inside (P4)."""

    client: GhClient
    ledger: sqlite3.Connection
    clock: Clock
    sleeper: Sleeper
    spawner: ChunkRunSpawner
    python: str


class ChunkRunSpawner(Protocol):
    """The one way the scheduler starts a chunk child."""

    def spawn(self, argv: list[str]) -> ChunkRunHandle: ...


class ChunkRunHandle(Protocol):
    """One launched child: its pid and its exit, polled — never a bare
    blocking wait outside the loop's sleeper discipline."""

    @property
    def pid(self) -> int: ...

    def poll(self) -> int | None: ...


class PopenRunSpawner:
    """The production spawner around :class:`subprocess.Popen` — this
    module's only subprocess use (the AST law pins ``cli.py`` and
    ``status.py``, not this seam)."""

    def spawn(self, argv: list[str]) -> ChunkRunHandle:
        process: subprocess.Popen[bytes] = subprocess.Popen(argv)
        return _PopenHandle(process)


class _PopenHandle:
    """The Popen-backed handle (the Protocol's production side)."""

    def __init__(self, process: subprocess.Popen[bytes]) -> None:
        self._process = process

    @property
    def pid(self) -> int:
        return self._process.pid

    def poll(self) -> int | None:
        return self._process.poll()


def child_argv(
    python: str, plan_path: Path, chunk: int, *, no_merge: bool, milestone: str | None
) -> list[str]:
    """The child spelling (D1): a single-chunk ``dispatch run``; the
    round's ``--no-merge``/``--milestone`` ride through when set;
    ``--needs`` never does (children are single-chunk runs)."""
    argv = [
        python,
        "-m",
        "harness.cli",
        "dispatch",
        "run",
        "--plan",
        str(plan_path),
        "--chunk",
        str(chunk),
    ]
    if no_merge:
        argv.append("--no-merge")
    if milestone is not None:
        argv.extend(["--milestone", milestone])
    return argv


def parse_needs(rows: Sequence[str]) -> dict[int, frozenset[int]]:
    """The ``--needs <n>=<a,b,c>`` rows (D2): each row integers, comma
    separated; a malformed row or a chunk depending on itself is usage.
    A chunk with no row has the empty dependency set (vacuously
    satisfied). The plan-membership checks live with the parsed plan."""
    needs: dict[int, set[int]] = {}
    for row in rows:
        lhs_text, separator, rhs_text = row.partition("=")
        if not separator or not lhs_text.isdigit():
            raise Usage
        rhs_items = rhs_text.split(",")
        if not all(item.isdigit() for item in rhs_items):
            raise Usage
        lhs = int(lhs_text)
        deps = {int(item) for item in rhs_items}
        if lhs in deps:
            raise Usage
        needs.setdefault(lhs, set()).update(deps)
    return {chunk: frozenset(deps) for chunk, deps in needs.items()}


def _validate_needs(parsed: ParsedDispatchPlan, needs: Mapping[int, frozenset[int]]) -> None:
    """Every row's LHS and dep names a chunk of the parsed plan (D2) —
    otherwise usage, before any seam opens."""
    numbers = {chunk.number for chunk in parsed.chunks}
    for chunk_number, deps in needs.items():
        if chunk_number not in numbers or any(dep not in numbers for dep in deps):
            raise Usage


# --- the classification (D2; pure, so the tests drive it without any seam) ---


@dataclass(frozen=True)
class BlockedChunk:
    """One chunk whose dependencies are unsatisfied, with the numbers
    that block it."""

    chunk: int
    deps: frozenset[int]


@dataclass(frozen=True)
class ChunkPlan:
    """The four-way classification of one plan's chunks, ascending."""

    eligible: tuple[int, ...]
    landed: tuple[int, ...]
    active: tuple[int, ...]
    blocked: tuple[BlockedChunk, ...]


def classify_chunks(
    parsed: ParsedDispatchPlan,
    needs: Mapping[int, frozenset[int]],
    done_ids: frozenset[int],
    live_ids: frozenset[int],
    merged_branches: frozenset[str],
) -> ChunkPlan:
    """One pass: landed (a DONE row or a merged PR — never relaunched),
    then active (a live run — never adopted), then blocked (unsatisfied
    deps), then eligible."""
    branch_of = {chunk.number: chunk.branch for chunk in parsed.chunks}
    eligible: list[int] = []
    landed: list[int] = []
    active: list[int] = []
    blocked: list[BlockedChunk] = []
    for chunk in parsed.chunks:
        if chunk.number in done_ids or chunk.branch in merged_branches:
            landed.append(chunk.number)
            continue
        if chunk.number in live_ids:
            active.append(chunk.number)
            continue
        unsatisfied = frozenset(
            dep
            for dep in needs.get(chunk.number, frozenset())
            if dep not in done_ids and branch_of.get(dep) not in merged_branches
        )
        if unsatisfied:
            blocked.append(BlockedChunk(chunk=chunk.number, deps=unsatisfied))
        else:
            eligible.append(chunk.number)
    return ChunkPlan(
        eligible=tuple(sorted(eligible)),
        landed=tuple(sorted(landed)),
        active=tuple(sorted(active)),
        blocked=tuple(sorted(blocked, key=lambda row: row.chunk)),
    )


def _merged_branches(
    client: GhClient,
    parsed: ParsedDispatchPlan,
    done_ids: frozenset[int],
) -> frozenset[str]:
    """The branches of the plan's chunks holding a MERGED PR — one list
    read per chunk without a DONE row, ascending, once per invocation
    (D2: "done runs in the ledger or merged PRs", for the deps'
    satisfaction and the chunks' own landed check alike)."""
    branches: set[str] = set()
    for chunk in sorted(parsed.chunks, key=lambda item: item.number):
        if chunk.number in done_ids:
            continue
        if branch_has_merged_pull(client, chunk.branch):
            branches.add(chunk.branch)
    return frozenset(branches)


def _read_plan(plan_path: Path) -> str:
    try:
        return plan_path.read_text(encoding="utf-8")
    except OSError as error:
        raise Tooling("the dispatch plan is unreadable") from error


def _parse_plan(plan_text: str) -> ParsedDispatchPlan:
    parsed = parse_dispatch_plan(plan_text)
    if not isinstance(parsed, ParsedDispatchPlan):
        raise Tooling("the dispatch plan does not parse")
    return parsed


def ready_chunks(
    seams: SchedulerSeams, parsed: ParsedDispatchPlan, needs: Mapping[int, frozenset[int]]
) -> ChunkPlan:
    """The classification over the live facts: the ledger's done and
    live chunk ids, plus the merged-PR branches of the unsatisfied
    deps."""
    done = done_chunk_ids(seams.ledger)
    live = live_run_chunk_ids(seams.ledger)
    merged = _merged_branches(seams.client, parsed, done)
    return classify_chunks(parsed, needs, done, live, merged)


# --- the outcome and the loop ---


@dataclass(frozen=True)
class ChunkExit:
    """One launched chunk and its child's exit code."""

    chunk: int
    exit_code: int


@dataclass(frozen=True)
class SchedulerOutcome:
    """The run's typed result: every launched chunk with its exit (in
    launch order), the entry-time classification of the rest, and the
    failed chunk ids (the nonzero exits)."""

    started: tuple[ChunkExit, ...]
    landed: tuple[int, ...]
    active: tuple[int, ...]
    blocked: tuple[BlockedChunk, ...]
    failed: tuple[int, ...]


def run_ready_chunks(
    seams: SchedulerSeams,
    *,
    plan_path: Path,
    needs: Sequence[str],
    max_parallel: int,
    no_merge: bool,
    milestone: str | None,
) -> SchedulerOutcome:
    """The launch loop (D1): while children are in flight or a launch is
    possible, launch one chunk at a time under the cap and the stagger,
    reap exits, and let completions make dependents eligible. One launch
    per chunk per invocation — a failed child is reported, never
    relaunched (relaunch is ``dispatch resume``'s business)."""
    if not 1 <= max_parallel <= MAX_LIVE_SESSIONS:
        raise Usage
    parsed = _parse_plan(_read_plan(plan_path))
    needs_map = parse_needs(needs)
    _validate_needs(parsed, needs_map)
    done_entry = done_chunk_ids(seams.ledger)
    merged = _merged_branches(seams.client, parsed, done_entry)
    entry = classify_chunks(parsed, needs_map, done_entry, live_run_chunk_ids(seams.ledger), merged)
    started: list[ChunkExit] = []
    failed: list[int] = []
    children: list[tuple[int, ChunkRunHandle]] = []
    last_launch: datetime | None = None
    while True:
        still: list[tuple[int, ChunkRunHandle]] = []
        for chunk, handle in children:
            code = handle.poll()
            if code is None:
                still.append((chunk, handle))
            else:
                started.append(ChunkExit(chunk=chunk, exit_code=code))
                if code != 0:
                    failed.append(chunk)
        children = still
        plan_now = classify_chunks(
            parsed,
            needs_map,
            done_chunk_ids(seams.ledger),
            live_run_chunk_ids(seams.ledger),
            merged,
        )
        launched = {chunk for chunk, _ in children} | {exit_.chunk for exit_ in started}
        launchable = [chunk for chunk in plan_now.eligible if chunk not in launched]
        if not children and not launchable:
            break
        if len(children) < max_parallel and launchable:
            if last_launch is None:
                last_launch = _launch(seams, children, plan_path, launchable, no_merge, milestone)
                continue
            remaining = STAGGER_SECONDS - (seams.clock.now() - last_launch).total_seconds()
            if remaining <= 0:
                last_launch = _launch(seams, children, plan_path, launchable, no_merge, milestone)
                continue
            # The stagger is the only unmet condition: sleep exactly to
            # the mark (admission's exact-mark rule — same spelling,
            # same reason).
            seams.sleeper.sleep(remaining)
            continue
        seams.sleeper.sleep(float(SCHEDULER_POLL_SECONDS))
    return SchedulerOutcome(
        started=tuple(started),
        landed=entry.landed,
        active=entry.active,
        blocked=entry.blocked,
        failed=tuple(sorted(failed)),
    )


def _launch(
    seams: SchedulerSeams,
    children: list[tuple[int, ChunkRunHandle]],
    plan_path: Path,
    launchable: Sequence[int],
    no_merge: bool,
    milestone: str | None,
) -> datetime:
    """Start the lowest-numbered launchable chunk and return its launch
    instant (the stagger's mark)."""
    chunk = min(launchable)
    argv = child_argv(seams.python, plan_path, chunk, no_merge=no_merge, milestone=milestone)
    handle = seams.spawner.spawn(argv)
    children.append((chunk, handle))
    return seams.clock.now()
