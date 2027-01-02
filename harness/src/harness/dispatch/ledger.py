"""The dispatch ledger (design §13, stage-1 plan §4-§6): the SQLite
store of runs, stage runs and their events, plus the run state machine.

The store mirrors the ``issues/store.py`` idiom (WAL, busy_timeout,
versioned migrations); its home is ``<harness_home>/ledger.db`` —
mutable state outside the checkout (ruling Q6). Every state change is
:func:`apply_transition`: validate the ``(state, event)`` pair against
:data:`TRANSITIONS` (module data, every row citing the law section it
implements), write the new state **committed first**, then append the
``state.transition`` event to the JSONL log first and the ledger
``event`` table second (D3's sink order — the JSONL is the log of
record, P5). The effect the new state enables follows the write, so a
crash resumes from the written state (design §13; agent_dispatch §4).

Run identity: one live run per ``(plan_sha256, chunk_id)``; a second
:func:`get_or_create_run` while one is non-terminal is the typed
:class:`RunAlreadyActive` refusal. A terminal row is history — the
archive, never deleted (the AGENTS §7 closing posture applied to runs).
"""

from __future__ import annotations

import enum
import json
import sqlite3
import uuid
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from harness.clock import Clock
from harness.errors import Refused, Tooling
from harness.llm.client import TokenUsage, usage_document
from harness.logstore import Event, EventKind, EventStore, append, make_event
from harness.worktrees.leases import identity_for

#: The ledger's schema version (the issues store's versioning idiom).
SCHEMA_VERSION = 3

#: The ledger file under the harness home.
LEDGER_DB_NAME = "ledger.db"

_MIGRATIONS: tuple[tuple[int, tuple[str, ...]], ...] = (
    (
        1,
        (
            "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)",
            """
            CREATE TABLE IF NOT EXISTS run (
                run_id         TEXT PRIMARY KEY,
                plan_path      TEXT NOT NULL,
                plan_sha256    TEXT NOT NULL,
                chunk_id       INTEGER NOT NULL,
                branch         TEXT,
                worktree       TEXT,
                target_dir     TEXT,
                pr             INTEGER,
                state          TEXT NOT NULL,
                verified_sha   TEXT,
                no_merge       INTEGER NOT NULL DEFAULT 0,
                milestone      TEXT,
                fixup_attempts INTEGER NOT NULL DEFAULT 0,
                error_reason   TEXT,
                created_at     TEXT NOT NULL,
                updated_at     TEXT NOT NULL
            )
            """,
            """
            CREATE TABLE IF NOT EXISTS stage_run (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                run_id          TEXT NOT NULL REFERENCES run(run_id),
                stage           INTEGER NOT NULL,
                attempt         INTEGER NOT NULL,
                agent_kind      TEXT NOT NULL,
                model           TEXT,
                session_id      TEXT,
                pid             INTEGER,
                boot_id         TEXT,
                startticks      INTEGER,
                started_at      TEXT NOT NULL,
                ended_at        TEXT,
                exit_code       INTEGER,
                usage_json      TEXT,
                transcript_path TEXT,
                report_path     TEXT
            )
            """,
            "CREATE INDEX IF NOT EXISTS idx_stage_run_run ON stage_run(run_id, stage, attempt)",
            """
            CREATE TABLE IF NOT EXISTS event (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                ts        TEXT NOT NULL,
                event_id  TEXT NOT NULL,
                kind      TEXT NOT NULL,
                actor     TEXT NOT NULL,
                data_json TEXT NOT NULL,
                run_id    TEXT,
                chunk_id  TEXT,
                stage     INTEGER
            )
            """,
        ),
    ),
    # Chunk 9 (#2391): the compressed walk's run-shape fact — a resume
    # and the reconcile path must know the walk was stage-2-only (D8).
    # A v1 file migrates forward; ALTER TABLE ... ADD COLUMN with a
    # default is safe under SQLite's ordered, transactional application.
    (
        2,
        ("ALTER TABLE run ADD COLUMN compressed INTEGER NOT NULL DEFAULT 0",),
    ),
    # The merge queue's chunk 1 (#2505): the queue_entry and queue_batch
    # tables of the design plan's §5, verbatim, plus three indices —
    # the store's row mappers (harness/queue/rows.py) validate every
    # enum and timestamp cell, so no CHECK constraint. A v2 file
    # migrates forward with its rows intact; nothing existing is
    # dropped or rewritten (the migrate law: one entry, additive only).
    (
        3,
        (
            """
            CREATE TABLE IF NOT EXISTS queue_entry (
              pr INTEGER PRIMARY KEY, branch TEXT NOT NULL, head_sha TEXT NOT NULL,
              evidence_run_id INTEGER NOT NULL, evidence_started_at TEXT NOT NULL,
              state TEXT NOT NULL,             -- waiting | batched | landed | ejected | dropped
              batch_id INTEGER, position INTEGER,
              run_id TEXT,                     -- the owning walk, or NULL for a walk-less entry
              attempts INTEGER NOT NULL DEFAULT 0, singleton INTEGER NOT NULL DEFAULT 0,
              eject_reason TEXT, eject_detail TEXT,
              enqueued_at TEXT NOT NULL, updated_at TEXT NOT NULL
            )
            """,
            """
            CREATE TABLE IF NOT EXISTS queue_batch (
              batch_id INTEGER PRIMARY KEY, state TEXT NOT NULL,
              -- building | testing | green | landing | split | landed | aborted
              base_sha TEXT NOT NULL, branch TEXT NOT NULL, pr INTEGER, head_sha TEXT,
              tips_json TEXT NOT NULL,         -- position -> T_i, in order
              next_position INTEGER NOT NULL DEFAULT 1, next_since TEXT,
              evidence_run_id INTEGER, note TEXT, claimed_by TEXT,
              created_at TEXT NOT NULL, updated_at TEXT NOT NULL
            )
            """,
            "CREATE INDEX IF NOT EXISTS idx_queue_entry_state ON queue_entry(state)",
            "CREATE INDEX IF NOT EXISTS idx_queue_entry_batch ON queue_entry(batch_id, position)",
            "CREATE INDEX IF NOT EXISTS idx_queue_batch_state ON queue_batch(state)",
        ),
    ),
)


def connect(path: Path) -> sqlite3.Connection:
    """Open the ledger file with the connection law's pragmas (D1)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(path, isolation_level=None)
    conn.execute("PRAGMA journal_mode=WAL")
    conn.execute("PRAGMA busy_timeout=5000")
    return conn


def migrate(conn: sqlite3.Connection) -> int:
    """Apply every pending migration in one implicit transaction; return
    the final version. A second call applies zero statements."""
    conn.execute("BEGIN IMMEDIATE")
    try:
        conn.execute("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)")
        row = conn.execute("SELECT version FROM schema_version").fetchone()
        current = row[0] if row is not None else 0
        final = current
        for target, statements in _MIGRATIONS:
            if target <= current:
                continue
            for statement in statements:
                conn.execute(statement)
            final = target
        if final != current:
            conn.execute("DELETE FROM schema_version")
            conn.execute("INSERT INTO schema_version (version) VALUES (?)", (final,))
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return final


# --- the state machine (plan §5, decision D4) ---


class RunState(enum.StrEnum):
    """The run states of design §13 (``ready_for_merge`` is a check
    state, not a gate — operator ruling 2026-12-29)."""

    ADMITTED = "admitted"
    PREPARED = "prepared"
    STAGE1_RUNNING = "stage1_running"
    STAGE1_VERIFIED = "stage1_verified"
    STAGE2_RUNNING = "stage2_running"
    STAGE2_VERIFIED = "stage2_verified"
    STAGE3_RUNNING = "stage3_running"
    STAGE3_VERIFIED = "stage3_verified"
    PR_OPEN = "pr_open"
    WATCHING = "watching"
    FIXUP_RUNNING = "fixup_running"
    READY_FOR_MERGE = "ready_for_merge"
    MERGING = "merging"
    MERGED = "merged"
    FINISHING = "finishing"
    DONE = "done"
    FAILED = "failed"
    ABORTED = "aborted"


#: The terminal states: no event applies (the abort wildcard included —
#: a terminal run has nothing left to stop; the deny is the typed
#: truth). READY_FOR_MERGE is deliberately absent: the --no-merge park
#: is a legitimate walk end.
TERMINAL_STATES: frozenset[RunState] = frozenset({RunState.DONE, RunState.FAILED, RunState.ABORTED})


class DispatchEventKind(enum.StrEnum):
    """The typed event vocabulary of plan §5 (``pr_opened`` and
    ``fixup_spawned`` are ledger event records, not state edges — their
    spawns ride ``agent_spawn`` and the watch outcomes)."""

    PREPARE_DONE = "prepare_done"
    AGENT_SPAWN = "agent_spawn"
    STAGE_VERIFIED = "stage_verified"
    FAIL = "fail"
    ABORT = "abort"
    PR_OPENED = "pr_opened"
    WATCH_START = "watch_start"
    WATCH_OUTCOME = "watch_outcome"
    FIXUP_SPAWNED = "fixup_spawned"
    FIXUP_PUSHED = "fixup_pushed"
    FIXUP_EXHAUSTED = "fixup_exhausted"
    MERGE_START = "merge_start"
    MERGE_CONFIRMED = "merge_confirmed"
    QUEUE_EJECTED = "queue_ejected"
    FINISH_START = "finish_start"
    TEARDOWN_DONE = "teardown_done"


@dataclass(frozen=True)
class DispatchEvent:
    """One typed event: its kind plus the payload the rows consume
    (``fail``'s reason lands verbatim in ``error_reason``;
    ``watch_outcome``'s outcome selects the row — green, failing,
    conflict or timeout; the plan's table annotates ``agent_spawn`` and
    ``stage_verified`` with their stages, which the source state pins:
    an ``agent_spawn`` from PREPARED can only mean stage 1)."""

    kind: DispatchEventKind
    stage: int | None = None
    reason: str | None = None
    outcome: str | None = None


#: ``run`` rows carry the run path; the ``finish``-tagged row is
#: ``dispatch finish``'s reconciliation of an externally made merge (D5).
TransitionPath = Literal["run", "finish"]


@dataclass(frozen=True)
class Transition:
    """One ``state x event -> state`` row with its law citation. An
    ``outcome``-qualified row only matches the event carrying that
    outcome; a ``stage``-pinned row only matches the event carrying that
    stage (chunk 9's compressed walk: the same spawn/verify kinds move
    different states depending on which stage the walk is at); ``state
    is None`` is a wildcard (any non-terminal state) — the abort's and,
    since chunk 12 (#2460), the fail's."""

    state: RunState | None
    event: DispatchEventKind
    next: RunState
    cite: str
    path: TransitionPath = "run"
    outcome: str | None = None
    stage: int | None = None


TRANSITIONS: tuple[Transition, ...] = (
    Transition(
        RunState.ADMITTED,
        DispatchEventKind.PREPARE_DONE,
        RunState.PREPARED,
        "docs/agent_dispatch.org §6 (pre-warm before stage 2; the #1185"
        " start-point law lives in chunk 4's create)",
    ),
    Transition(
        RunState.ADMITTED,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "design §13: a doctor refusal fails the run before anything is created; agent_dispatch §2",
    ),
    Transition(
        RunState.PREPARED,
        DispatchEventKind.AGENT_SPAWN,
        RunState.STAGE1_RUNNING,
        "agent_dispatch §2 (spawn), §5 (assembled prompt: discipline + chunk prompt)",
        stage=1,
    ),
    Transition(
        RunState.PREPARED,
        DispatchEventKind.AGENT_SPAWN,
        RunState.STAGE2_RUNNING,
        "chunk-9 compressed mode (stage-1 chunk-9 plan D8): the docs-only"
        " walk spawns the implementer first — one stage does all three",
        stage=2,
    ),
    Transition(
        RunState.STAGE1_RUNNING,
        DispatchEventKind.STAGE_VERIFIED,
        RunState.STAGE1_VERIFIED,
        "docs/agent_dispatch.org §3 (stage-exit verification)",
        stage=1,
    ),
    Transition(
        RunState.STAGE1_RUNNING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "agent_dispatch §3 (a finding is typed evidence, never a crash)",
    ),
    Transition(
        RunState.STAGE1_VERIFIED,
        DispatchEventKind.AGENT_SPAWN,
        RunState.STAGE2_RUNNING,
        "agent_dispatch §3 (evidence handoff, operator ruling 2026-12-07)",
        stage=2,
    ),
    Transition(
        RunState.STAGE2_RUNNING,
        DispatchEventKind.STAGE_VERIFIED,
        RunState.STAGE2_VERIFIED,
        "docs/agent_dispatch.org §3",
        stage=2,
    ),
    Transition(
        RunState.STAGE2_RUNNING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "agent_dispatch §3",
    ),
    Transition(
        RunState.STAGE2_VERIFIED,
        DispatchEventKind.AGENT_SPAWN,
        RunState.STAGE3_RUNNING,
        "agent_dispatch §2 (stage-3 scope: rebase, review, push, PR-open)",
        stage=3,
    ),
    Transition(
        RunState.STAGE2_VERIFIED,
        DispatchEventKind.STAGE_VERIFIED,
        RunState.PR_OPEN,
        "chunk-9 compressed mode (stage-1 chunk-9 plan D8), re-cited"
        " under ruling Q5, #2461 option A: the ORCHESTRATOR's ship"
        " verified the PR facts without a stage-3 spawn (pr open ran;"
        " verify_pr_facts clean)",
        stage=3,
    ),
    Transition(
        RunState.STAGE3_RUNNING,
        DispatchEventKind.STAGE_VERIFIED,
        RunState.STAGE3_VERIFIED,
        "ruling Q5, #2461 option A (agent_dispatch §2 re-read): a"
        " stage-3 agent's scope ends at its report — the local facts"
        " verify first, the orchestrator ships after",
        stage=3,
    ),
    Transition(
        RunState.STAGE3_VERIFIED,
        DispatchEventKind.STAGE_VERIFIED,
        RunState.PR_OPEN,
        "ruling Q5, #2461 option A: the orchestrator's ship verified"
        " the PR facts (pr open ran; verify_pr_facts clean)",
        stage=3,
    ),
    Transition(
        RunState.STAGE3_RUNNING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "agent_dispatch §3",
    ),
    Transition(
        RunState.PR_OPEN,
        DispatchEventKind.WATCH_START,
        RunState.WATCHING,
        "agent_dispatch §2 (the dispatcher owns the CI watch)",
    ),
    Transition(
        RunState.WATCHING,
        DispatchEventKind.WATCH_OUTCOME,
        RunState.READY_FOR_MERGE,
        "operator ruling 2026-12-29 (design §13: a check state — every"
        " required check green ∧ mergeStateStatus CLEAN ∧ head =="
        " verified SHA)",
        outcome="green",
    ),
    Transition(
        RunState.WATCHING,
        DispatchEventKind.WATCH_OUTCOME,
        RunState.FIXUP_RUNNING,
        "design §13 (the fixup loop: Failing(bundle) → fixup agent); agent_dispatch §2",
        outcome="failing",
    ),
    Transition(
        RunState.WATCHING,
        DispatchEventKind.WATCH_OUTCOME,
        RunState.FIXUP_RUNNING,
        "design §13 (BehindOrDirty → pr rebase → RebaseConflict → fixup with the rebase task)",
        outcome="conflict",
    ),
    Transition(
        RunState.WATCHING,
        DispatchEventKind.WATCH_OUTCOME,
        RunState.FAILED,
        "design §13 (PendingTimeout → failed(watch_timeout) with the PR"
        " URL; resume re-enters at watching)",
        outcome="timeout",
    ),
    Transition(
        RunState.FIXUP_RUNNING,
        DispatchEventKind.FIXUP_PUSHED,
        RunState.WATCHING,
        "design §13 (pr watch again)",
    ),
    Transition(
        RunState.FIXUP_RUNNING,
        DispatchEventKind.FIXUP_EXHAUSTED,
        RunState.FAILED,
        "design §13 (at most three attempts)",
    ),
    Transition(
        RunState.FIXUP_RUNNING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "design §16 (typed refusals; a fixup agent's crash is evidence)",
    ),
    Transition(
        RunState.READY_FOR_MERGE,
        DispatchEventKind.MERGE_START,
        RunState.MERGING,
        "design §13, §10, §16: the ONLY run-path edge out of"
        " ready_for_merge, through pr merge's guards (operator ruling"
        " 2026-12-29)",
    ),
    Transition(
        RunState.MERGING,
        DispatchEventKind.MERGE_CONFIRMED,
        RunState.MERGED,
        "design §10 (watch-merge confirms MERGED, records the merge commit)",
    ),
    Transition(
        RunState.MERGING,
        DispatchEventKind.QUEUE_EJECTED,
        RunState.FIXUP_RUNNING,
        "merge-queue design §4 D11 (an ejection is the queue's red watch:"
        " the fixup round takes its evidence)",
        outcome="conflict",
    ),
    Transition(
        RunState.MERGING,
        DispatchEventKind.QUEUE_EJECTED,
        RunState.FIXUP_RUNNING,
        "merge-queue design §4 D11 (an ejection is the queue's red watch:"
        " the fixup round takes its evidence)",
        outcome="red",
    ),
    Transition(
        RunState.MERGING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "design §10 (MergeRefused et al. are typed; never retried)",
    ),
    Transition(
        RunState.READY_FOR_MERGE,
        DispatchEventKind.MERGE_CONFIRMED,
        RunState.MERGED,
        "design §13 (dispatch finish verifies a merge that already"
        " happened); finish-path only (D5)",
        path="finish",
    ),
    Transition(
        RunState.MERGED,
        DispatchEventKind.FINISH_START,
        RunState.FINISHING,
        "agent_dispatch §2 (the dispatcher owns teardown and the at-merge closures)",
    ),
    Transition(
        RunState.FINISHING,
        DispatchEventKind.TEARDOWN_DONE,
        RunState.DONE,
        "agent_dispatch §2; AGENTS §8 (guarded teardown, anchored removal)",
    ),
    Transition(
        RunState.FINISHING,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "design §16 (a teardown guard refusal is a typed refusal; resumable)",
    ),
    Transition(
        None,
        DispatchEventKind.ABORT,
        RunState.ABORTED,
        "design §13 (stops only the children the harness itself started"
        " (by pid) and removes nothing); non-terminal states only — a"
        " terminal run has nothing left to stop",
    ),
    Transition(
        None,
        DispatchEventKind.FAIL,
        RunState.FAILED,
        "#2460 + design §13 + agent_dispatch §3: failing is never denied"
        " — every non-terminal state records its failure; the per-state"
        " FAIL rows above keep their specific citations (first match"
        " wins; every row targets FAILED)",
    ),
)

#: The run-path rows: every row except the finish-tagged reconciliation
#: edge (D5) — the property walks these and these only.
RUN_PATH_TRANSITIONS: tuple[Transition, ...] = tuple(
    row for row in TRANSITIONS if row.path == "run"
)


class TransitionDenied(Refused):
    """The ``(state, event)`` pair is not a table row (exit 3)."""

    def __init__(self, state: RunState, event: DispatchEvent) -> None:
        super().__init__("TransitionDenied")
        self.state = state
        self.event = event

    def detail(self) -> dict[str, object]:
        return {"state": self.state.value, "event": self.event.kind.value}


class RunAlreadyActive(Refused):
    """A live run already exists for the (plan_sha256, chunk) pair."""

    def __init__(self, run_id: str) -> None:
        super().__init__("RunAlreadyActive")
        self.run_id = run_id

    def detail(self) -> dict[str, object]:
        return {"run_id": self.run_id}


def _matches(row: Transition, state: RunState, event: DispatchEvent) -> bool:
    if row.event is not event.kind:
        return False
    if row.outcome is not None and row.outcome != event.outcome:
        return False
    if row.stage is not None and row.stage != event.stage:
        return False
    if row.state is None:
        return state not in TERMINAL_STATES
    return row.state is state


def next_state_of(state: RunState, event: DispatchEvent) -> RunState | None:
    """The pure table lookup: the next state, or ``None`` when the pair
    is not a row (the deny is total)."""
    for row in TRANSITIONS:
        if _matches(row, state, event):
            return row.next
    return None


# --- typed rows ---


@dataclass(frozen=True)
class Run:
    """One ``run`` row (plan §4's DDL)."""

    run_id: str
    plan_path: str
    plan_sha256: str
    chunk_id: int
    branch: str | None
    worktree: str | None
    target_dir: str | None
    pr: int | None
    state: RunState
    verified_sha: str | None
    no_merge: bool
    milestone: str | None
    fixup_attempts: int
    error_reason: str | None
    created_at: str
    updated_at: str
    compressed: bool


_RUN_COLUMNS = (
    "run_id, plan_path, plan_sha256, chunk_id, branch, worktree, target_dir, pr, "
    "state, verified_sha, no_merge, milestone, fixup_attempts, error_reason, "
    "created_at, updated_at, compressed"
)


def _int_cell(value: object) -> int:
    """A required SQLite integer cell; anything else is schema drift —
    loud, never guessed."""
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Tooling("the ledger row carried a non-integer cell")


def _run_of(row: tuple[object, ...]) -> Run:
    return Run(
        run_id=str(row[0]),
        plan_path=str(row[1]),
        plan_sha256=str(row[2]),
        chunk_id=_int_cell(row[3]),
        branch=row[4] if isinstance(row[4], str) else None,
        worktree=row[5] if isinstance(row[5], str) else None,
        target_dir=row[6] if isinstance(row[6], str) else None,
        pr=row[7] if isinstance(row[7], int) and not isinstance(row[7], bool) else None,
        state=RunState(str(row[8])),
        verified_sha=row[9] if isinstance(row[9], str) else None,
        no_merge=bool(row[10]),
        milestone=row[11] if isinstance(row[11], str) else None,
        fixup_attempts=_int_cell(row[12]),
        error_reason=row[13] if isinstance(row[13], str) else None,
        created_at=str(row[14]),
        updated_at=str(row[15]),
        compressed=bool(row[16]),
    )


def get_run(conn: sqlite3.Connection, run_id: str) -> Run | None:
    row = conn.execute(f"SELECT {_RUN_COLUMNS} FROM run WHERE run_id = ?", (run_id,)).fetchone()
    return _run_of(row) if row is not None else None


def _require_run(conn: sqlite3.Connection, run_id: str) -> Run:
    run = get_run(conn, run_id)
    if run is None:
        raise Tooling(f"no run row for {run_id}")
    return run


def get_or_create_run(
    conn: sqlite3.Connection,
    *,
    plan_path: str,
    plan_sha256: str,
    chunk_id: int,
    clock: Clock,
) -> Run:
    """The one live run per (plan_sha256, chunk_id) (plan §4): a live
    predecessor refuses; terminal predecessors are history and a fresh
    ``run_id`` mints."""
    rows = conn.execute(
        f"SELECT {_RUN_COLUMNS} FROM run WHERE plan_sha256 = ? AND chunk_id = ? "
        "ORDER BY created_at DESC, rowid DESC",
        (plan_sha256, chunk_id),
    ).fetchall()
    for row in rows:
        existing = _run_of(row)
        if existing.state not in TERMINAL_STATES:
            raise RunAlreadyActive(existing.run_id)
    stamp = clock.now().isoformat()
    run_id = uuid.uuid4().hex
    conn.execute(
        "INSERT INTO run (run_id, plan_path, plan_sha256, chunk_id, state, no_merge, "
        "fixup_attempts, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 0, 0, ?, ?)",
        (run_id, plan_path, plan_sha256, chunk_id, RunState.ADMITTED.value, stamp, stamp),
    )
    run = get_run(conn, run_id)
    assert run is not None
    return run


def latest_run_id_for(conn: sqlite3.Connection, *, plan_sha256: str, chunk_id: int) -> str | None:
    """The newest run row for the ``(plan_sha256, chunk_id)`` pair —
    the ``--from`` entry's lookup (the row may sit in any state)."""
    row = conn.execute(
        "SELECT run_id FROM run WHERE plan_sha256 = ? AND chunk_id = ? "
        "ORDER BY created_at DESC, rowid DESC LIMIT 1",
        (plan_sha256, chunk_id),
    ).fetchone()
    return str(row[0]) if row is not None else None


def update_run(
    conn: sqlite3.Connection,
    run_id: str,
    *,
    branch: str | None = None,
    worktree: str | None = None,
    target_dir: str | None = None,
    pr: int | None = None,
    verified_sha: str | None = None,
    no_merge: bool | None = None,
    milestone: str | None = None,
    compressed: bool | None = None,
) -> Run:
    """Set the prepare/verify facts (``None`` leaves a field unchanged —
    no field of the run row is ever nulled after being set)."""
    _require_run(conn, run_id)
    assignments: list[str] = []
    parameters: list[object] = []
    for column, value in (
        ("branch", branch),
        ("worktree", worktree),
        ("target_dir", target_dir),
        ("pr", pr),
        ("verified_sha", verified_sha),
        ("milestone", milestone),
    ):
        if value is not None:
            assignments.append(f"{column} = ?")
            parameters.append(value)
    if no_merge is not None:
        assignments.append("no_merge = ?")
        parameters.append(1 if no_merge else 0)
    if compressed is not None:
        assignments.append("compressed = ?")
        parameters.append(1 if compressed else 0)
    if assignments:
        conn.execute(
            f"UPDATE run SET {', '.join(assignments)} WHERE run_id = ?",
            (*parameters, run_id),
        )
    return _require_run(conn, run_id)


def increment_fixup_attempts(conn: sqlite3.Connection, run_id: str) -> Run:
    """One fixup attempt more (the bound's counter, plan §11)."""
    conn.execute("UPDATE run SET fixup_attempts = fixup_attempts + 1 WHERE run_id = ?", (run_id,))
    return _require_run(conn, run_id)


# --- stage runs (plan §4's stage_run DDL; D8's pid-before-wait law) ---


@dataclass(frozen=True)
class StageRun:
    """One ``stage_run`` row."""

    id: int
    run_id: str
    stage: int
    attempt: int
    agent_kind: str
    model: str | None
    session_id: str | None
    pid: int | None
    boot_id: str | None
    startticks: int | None
    started_at: str
    ended_at: str | None
    exit_code: int | None
    usage_json: str | None
    transcript_path: str | None
    report_path: str | None


_STAGE_RUN_COLUMNS = (
    "id, run_id, stage, attempt, agent_kind, model, session_id, pid, boot_id, "
    "startticks, started_at, ended_at, exit_code, usage_json, transcript_path, report_path"
)


def _stage_run_of(row: tuple[object, ...]) -> StageRun:
    return StageRun(
        id=_int_cell(row[0]),
        run_id=str(row[1]),
        stage=_int_cell(row[2]),
        attempt=_int_cell(row[3]),
        agent_kind=str(row[4]),
        model=row[5] if isinstance(row[5], str) else None,
        session_id=row[6] if isinstance(row[6], str) else None,
        pid=row[7] if isinstance(row[7], int) and not isinstance(row[7], bool) else None,
        boot_id=row[8] if isinstance(row[8], str) else None,
        startticks=(row[9] if isinstance(row[9], int) and not isinstance(row[9], bool) else None),
        started_at=str(row[10]),
        ended_at=row[11] if isinstance(row[11], str) else None,
        exit_code=(row[12] if isinstance(row[12], int) and not isinstance(row[12], bool) else None),
        usage_json=row[13] if isinstance(row[13], str) else None,
        transcript_path=row[14] if isinstance(row[14], str) else None,
        report_path=row[15] if isinstance(row[15], str) else None,
    )


def _stage_runs_of(
    conn: sqlite3.Connection, query: str, parameters: tuple[object, ...]
) -> tuple[StageRun, ...]:
    rows = conn.execute(
        f"SELECT {_STAGE_RUN_COLUMNS} FROM stage_run {query}", parameters
    ).fetchall()
    return tuple(_stage_run_of(row) for row in rows)


def record_spawn(
    conn: sqlite3.Connection,
    *,
    run_id: str,
    stage: int,
    attempt: int,
    agent_kind: str,
    model: str | None,
    session_id: str | None,
    pid: int | None,
    boot_id: str | None,
    startticks: int | None,
    clock: Clock,
) -> int:
    """Write the spawn row — the pid triple recorded BEFORE any wait
    (D8) — and return its id."""
    cursor = conn.execute(
        "INSERT INTO stage_run (run_id, stage, attempt, agent_kind, model, session_id, "
        "pid, boot_id, startticks, started_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (
            run_id,
            stage,
            attempt,
            agent_kind,
            model,
            session_id,
            pid,
            boot_id,
            startticks,
            clock.now().isoformat(),
        ),
    )
    row_id = cursor.lastrowid
    if row_id is None:
        raise Tooling("the stage_run insert produced no row id")
    return row_id


def record_exit(
    conn: sqlite3.Connection,
    stage_run_id: int,
    *,
    exit_code: int,
    usage: TokenUsage | None = None,
    transcript_path: str | None = None,
    clock: Clock,
) -> None:
    """Fill the exit facts; ``ended_at`` rides the injected clock. The
    parsed block's spill path is written later by
    :func:`set_stage_report_path` — it exists only once verification
    parsed the report."""
    document = json.dumps(usage_document(usage))
    conn.execute(
        "UPDATE stage_run SET ended_at = ?, exit_code = ?, usage_json = ?, "
        "transcript_path = ? WHERE id = ?",
        (
            clock.now().isoformat(),
            exit_code,
            document,
            transcript_path,
            stage_run_id,
        ),
    )


def set_stage_report_path(conn: sqlite3.Connection, stage_run_id: int, path: str) -> None:
    """Pin the spilled evidence file beside the stage's exit row (the
    resume path re-reads it — the §3 evidence handoff is data)."""
    conn.execute("UPDATE stage_run SET report_path = ? WHERE id = ?", (path, stage_run_id))


def stage_run_by_id(conn: sqlite3.Connection, stage_run_id: int) -> StageRun | None:
    rows = _stage_runs_of(conn, "WHERE id = ?", (stage_run_id,))
    return rows[0] if rows else None


def latest_stage_run(conn: sqlite3.Connection, run_id: str, stage: int) -> StageRun | None:
    """The stage's highest-attempt row (resume reconciliation's read)."""
    rows = _stage_runs_of(
        conn,
        "WHERE run_id = ? AND stage = ? ORDER BY attempt DESC, id DESC LIMIT 1",
        (run_id, stage),
    )
    return rows[0] if rows else None


def stage_runs(conn: sqlite3.Connection, run_id: str) -> tuple[StageRun, ...]:
    return _stage_runs_of(conn, "WHERE run_id = ? ORDER BY id", (run_id,))


def unended_signal_triples(
    conn: sqlite3.Connection, run_id: str
) -> tuple[tuple[int, str, int], ...]:
    """The ``(pid, boot_id, startticks)`` triples of this run's
    unfinished stage children — abort's only signal candidates (the
    recorded pids; a child without a full recorded triple is never
    signalled)."""
    rows = conn.execute(
        "SELECT pid, boot_id, startticks FROM stage_run "
        "WHERE run_id = ? AND ended_at IS NULL "
        "AND pid IS NOT NULL AND boot_id IS NOT NULL AND startticks IS NOT NULL",
        (run_id,),
    ).fetchall()
    return tuple((_int_cell(row[0]), str(row[1]), _int_cell(row[2])) for row in rows)


def live_stage_runs(conn: sqlite3.Connection, *, proc_root: Path) -> tuple[StageRun, ...]:
    """The unfinished stage runs whose recorded identity is still live
    (the recycled-pid guard: pid alive ∧ same boot_id ∧ same
    startticks — ``leases.py``'s triple, admission D7's source)."""
    unfinished = _stage_runs_of(conn, "WHERE ended_at IS NULL", ())
    live: list[StageRun] = []
    for row in unfinished:
        if row.pid is None or row.boot_id is None or row.startticks is None:
            continue
        identity = identity_for(row.pid, proc_root)
        if (
            identity is not None
            and identity.boot_id == row.boot_id
            and identity.startticks == row.startticks
        ):
            live.append(row)
    return tuple(live)


# --- the scheduler's chunk-level reads (stage-1 chunk-9 plan D2) ---


def done_chunk_ids(conn: sqlite3.Connection) -> frozenset[int]:
    """The chunk ids holding a ``done`` run row — any plan sha (the plan
    file may have drifted since the dep ran; the merged-PR read is the
    designed cover, D2's rule "done runs in the ledger or merged PRs")."""
    rows = conn.execute(
        "SELECT DISTINCT chunk_id FROM run WHERE state = ?", (RunState.DONE.value,)
    ).fetchall()
    return frozenset(_int_cell(row[0]) for row in rows)


def live_run_chunk_ids(conn: sqlite3.Connection) -> frozenset[int]:
    """The chunk ids holding a non-terminal run row: a crashed mid-flight
    run is ``dispatch resume``'s business — the scheduler reports it
    active, never adopts it (the SessionLive leniency one level up)."""
    placeholders = ", ".join("?" for _ in TERMINAL_STATES)
    rows = conn.execute(
        f"SELECT DISTINCT chunk_id FROM run WHERE state NOT IN ({placeholders})",
        tuple(state.value for state in TERMINAL_STATES),
    ).fetchall()
    return frozenset(_int_cell(row[0]) for row in rows)


# --- the event sinks (D3: JSONL first, ledger row second) ---


def log_run_event(
    conn: sqlite3.Connection,
    store: EventStore,
    clock: Clock,
    *,
    kind: EventKind,
    data: dict[str, object],
    run_id: str | None = None,
    chunk_id: str | None = None,
    stage: int | None = None,
) -> Event:
    """Append one event to the JSONL log first, then mirror it into the
    ledger ``event`` table (D3's sink order)."""
    event = make_event(
        kind, "harness", data, clock=clock, run_id=run_id, chunk_id=chunk_id, stage=stage
    )
    append(store, event)
    conn.execute(
        "INSERT INTO event (ts, event_id, kind, actor, data_json, run_id, chunk_id, stage) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        (
            event.ts,
            event.event_id,
            event.kind.value,
            event.actor,
            json.dumps(dict(event.data)),
            event.run_id,
            event.chunk_id,
            event.stage,
        ),
    )
    return event


def last_refusal_kind(conn: sqlite3.Connection, verb: str) -> str | None:
    """The most recent refusal event's reason kind for the verb (a
    bounded recent window) — the merge guard's typed name for the run
    row's ``error_reason``. The gh client's events carry no run id, so
    the verb keys the scan."""
    rows = conn.execute(
        "SELECT data_json FROM event WHERE kind = ? ORDER BY id DESC LIMIT 12",
        (EventKind.REFUSAL.value,),
    ).fetchall()
    for row in rows:
        data = json.loads(str(row[0]))
        if data.get("verb") == verb:
            kind = data.get("reason_kind")
            if isinstance(kind, str):
                return kind
    return None


def apply_transition(
    conn: sqlite3.Connection,
    *,
    store: EventStore,
    clock: Clock,
    run_id: str,
    event: DispatchEvent,
) -> Run:
    """Validate the ``(state, event)`` pair against :data:`TRANSITIONS`,
    write the new state committed first, then append the
    ``state.transition`` event to both sinks (D3). The caller performs
    the effect the new state enables only after this returned —
    write-before-apply is structural."""
    run = _require_run(conn, run_id)
    target = next_state_of(run.state, event)
    if target is None:
        raise TransitionDenied(run.state, event)
    error_reason = event.reason if event.reason is not None else run.error_reason
    stamp = clock.now().isoformat()
    conn.execute(
        "UPDATE run SET state = ?, updated_at = ?, error_reason = ? WHERE run_id = ?",
        (target.value, stamp, error_reason, run_id),
    )
    log_run_event(
        conn,
        store,
        clock,
        kind=EventKind.STATE_TRANSITION,
        data={"from": run.state.value, "to": target.value, "event": event.kind.value},
        run_id=run_id,
        stage=event.stage,
    )
    updated = _require_run(conn, run_id)
    return updated


def force_state(
    conn: sqlite3.Connection,
    *,
    store: EventStore,
    clock: Clock,
    run_id: str,
    target: RunState,
    event_note: str,
) -> Run:
    """The resume/reconciliation writer (docs/agent_dispatch.org §4):
    put the ledger where the worktree and PR facts say the run is,
    clear ``error_reason`` to NULL (a re-entered run has no error yet —
    #2517), and log the recovery as a ``state.transition`` event. Never
    used on the forward path — :func:`apply_transition` and
    :data:`TRANSITIONS` own that; the reconciliation entries are the
    plan §5 table's own citations (``watch_timeout``'s "resume re-enters
    at watching", design §13's ``merging`` re-entry)."""
    run = _require_run(conn, run_id)
    stamp = clock.now().isoformat()
    conn.execute(
        "UPDATE run SET state = ?, updated_at = ?, error_reason = NULL WHERE run_id = ?",
        (target.value, stamp, run_id),
    )
    log_run_event(
        conn,
        store,
        clock,
        kind=EventKind.STATE_TRANSITION,
        data={"from": run.state.value, "to": target.value, "event": event_note},
        run_id=run_id,
    )
    return _require_run(conn, run_id)
