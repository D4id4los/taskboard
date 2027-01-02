"""The dispatch orchestrator (design §13, stage-1 plan §6, §11;
decisions D5-D9, D14-D16): ``dispatch run``, ``finish``, ``resume``,
``abort``.

The law this module implements:

- The harness merges ONLY through chunk 5's guarded ``pr merge`` —
  never around it, never with a pending or failing check;
  ``--no-merge`` parks at ``ready_for_merge``. The §17 point-B
  staging (first merge by hand) ended with chunk 9 (#2391): the
  default is the unattended merge through the same guards.
- It waits where an agent would have been killed (a floor, a stagger,
  a CI watch) and never asks an agent to wait (P3).
- Every state transition is written to the ledger before it is applied
  (``apply_transition``); a crash resumes from the written state after
  reconciling it against the worktree and the PR facts (§6, D6).
- Children are stopped by their recorded pid only — never by command
  pattern — and ``abort`` removes nothing (design §13).
- The fixup attempts are bounded (``FIXUP_MAX_ATTEMPTS``).
- The base reconcile at every ``watching`` entry is CONFLICT-ONLY
  (the 2027-01-01 non-strict ruleset, plan §5.2): the walk rebases
  nothing — a merely-behind PR needs no rebase and no re-run — and
  only a ``DIRTY`` merge state routes to the fixup round; stacked
  branches stay ``harness git rebase-stack``'s manual business.
- A red-``main`` merge refusal is a WAIT, not a failure (2027-01-01,
  plan §5.3): note, injected sleep, re-enter the watch, bounded by
  ``MAIN_RED_POLL_LIMIT`` into the pending park; a ``ci-fix`` PR
  merges through.
- The evidence block forwarded to stage 3 is the stage-2 hand-off
  block's ``gates``, ``tests_added``, ``goldens_touched`` and
  ``deviations`` verbatim (docs/agent_dispatch.org §3).
- The package gates are re-run by the harness itself at HEAD (D10).
- The agent environment is inherited unchanged in v1 (ruling Q5).
- ``wt teardown`` is the only removal and it runs through chunk 4's
  guarded code, never around it.
"""

from __future__ import annotations

import contextlib
import enum
import hashlib
import os
import signal
import sqlite3
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Literal

from harness.cache.target_dir import resolve_slug
from harness.clock import Clock
from harness.config import (
    ABORT_GRACE_SECONDS,
    FIXUP_MAX_ATTEMPTS,
    QUEUE_MODE,
    QUEUE_POLL_LIMIT,
    QUEUE_POLL_SECONDS,
    STAGE_RETRY_DELAY_SECONDS,
    STAGE_RETRY_MAX,
    roster_for,
)
from harness.dispatch.admission import (
    AdmissionTimeout,
    MemInfoUnreadable,
    wait_for_admission,
)
from harness.dispatch.agents import AgentDeath, AgentExit, AgentRunner
from harness.dispatch.closures import run_closures
from harness.dispatch.filing import file_out_of_scope
from harness.dispatch.ledger import (
    TERMINAL_STATES,
    DispatchEvent,
    DispatchEventKind,
    Run,
    RunState,
    apply_transition,
    force_state,
    get_or_create_run,
    get_run,
    increment_fixup_attempts,
    latest_run_id_for,
    latest_stage_run,
    log_run_event,
    record_exit,
    record_spawn,
    set_stage_report_path,
    unended_signal_triples,
    update_run,
)
from harness.dispatch.report_block import StageReport
from harness.dispatch.verify import (
    StageFacts,
    Verification,
    report_is_missing,
    verify_pr_facts,
    verify_stage,
)
from harness.errors import HarnessError, Refused, Tooling, Usage
from harness.gates.quality import run_package_gates
from harness.gh.client import GhClient, GhPolicy, Transport
from harness.gh.issues import issue_get
from harness.gh.milestones import issue_milestone_set, milestone_create
from harness.gh.pulls import pull_get
from harness.gh.rulesets import required_contexts
from harness.issues.store import record_chunk_link
from harness.logstore import EventKind, EventStore
from harness.pr.bundle import pr_bundle
from harness.pr.merge import MainRed, MergeStateNotClean, pr_merge
from harness.pr.merge_watch import WatchTimedOut, pr_watch_merge
from harness.pr.open import OpenOutcome, pr_open, push_branch, push_mode_of, render_pr_body
from harness.pr.watch import (
    BehindOrDirty,
    Failing,
    Green,
    PendingTimeout,
    PrClosed,
    pr_status,
    pr_wait,
)
from harness.prompts.assemble import (
    COMPRESSED_NOTE,
    KIND_DISCIPLINE,
    KIND_FAILURE_BUNDLE,
    Prompt,
    build_prompt,
    render_retry_note,
)
from harness.prompts.discipline import render_discipline
from harness.prompts.dispatch_plan import (
    ParsedChunk,
    ParsedDispatchPlan,
    parse_dispatch_plan,
)
from harness.prompts.templates import load
from harness.queue.store import get_entry
from harness.queue.walk import (
    AlreadyMerged,
    Ejected,
    Fail,
    Wait,
    complete_landing,
    ejection_fixup,
    queue_step,
)
from harness.runner import SubprocessRunner
from harness.sleep import Sleeper
from harness.worktrees.leases import identity_for, lease_path
from harness.worktrees.lifecycle import AlreadyWarm, create, prewarm, teardown

#: The fixup agent's stage_run stage marker: the DDL comment's "1|2|3"
#: stages gain 0 for fixup attempts (kind ``fixer``, plan §11.5).
FIXUP_STAGE_MARKER = 0

_STAGE_KINDS: dict[int, str] = {1: "planner", 2: "implementer", 3: "reviewer"}


# --- the seams and the spec ---


@dataclass(frozen=True)
class Seams:
    """Everything the orchestrator acts through: injected, never
    constructed inside (P4's pure-verb law applied to the loop)."""

    runner: SubprocessRunner
    client: GhClient
    agent_runner: AgentRunner
    store: EventStore
    ledger: sqlite3.Connection
    clock: Clock
    sleeper: Sleeper
    home: Path
    main_checkout: Path
    scratch_dir: Path
    meminfo_path: Path
    proc_root: Path
    script: Path
    target_env: dict[str, str]
    issues_conn: sqlite3.Connection | None = None
    #: The one way a recorded child is signalled (abort's seam — tests
    #: inject a recorder; production kills the real pid).
    signal_pid: Callable[[int, int], None] = os.kill
    #: A stage kind's reasoning variant overridden on this machine (the
    #: provider file's ``[roster]`` table, #2518); empty is the committed
    #: roster's variant.
    roster_variants: Mapping[str, str] = field(default_factory=dict)
    #: The merge queue's rollout mode (stage-1 chunk-4 plan D16, design
    #: D14): defaults to ``QUEUE_MODE`` (``"shadow"`` on landing); tests
    #: force ``"enforce"`` through ``replace(seams, queue_mode="enforce")``.
    queue_mode: str = QUEUE_MODE


@dataclass(frozen=True)
class RunSpec:
    """``dispatch run``'s arguments (plan §11). ``compressed`` runs the
    docs-only walk — one implementer stage does all three (D8); the CLI
    refuses it together with ``--from`` and the orchestrator refuses it
    on a chunk the dispatch plan does not mark docs-only."""

    plan_path: Path
    chunk: int
    no_merge: bool = False
    milestone: str | None = None
    from_state: RunState | None = None
    compressed: bool = False


class Verdict(enum.StrEnum):
    """The typed end of one verb call (the CLI maps these onto the
    exit-code contract)."""

    COMPLETED = "completed"
    PARKED = "parked"
    FAILED = "failed"
    ABORTED = "aborted"
    PENDING = "pending"  # finish on a run whose PR is not merged yet


@dataclass(frozen=True)
class DispatchOutcome:
    """One verb call's typed result."""

    run_id: str
    state: RunState
    verdict: Verdict
    pr: int | None = None
    pr_url: str | None = None
    error_reason: str | None = None


@dataclass(frozen=True)
class AbortOutcome:
    """``dispatch abort``'s typed result: the recorded pids the harness
    verified and signalled — never a command pattern."""

    run_id: str
    state: RunState
    signalled: tuple[int, ...]


class RunNotResumable(Refused):
    """The run's state and reason admit no resume (exit 3)."""

    def __init__(self, reason: str) -> None:
        super().__init__("RunNotResumable")
        self.reason = reason

    def detail(self) -> dict[str, object]:
        return {"reason": self.reason}


class SessionLive(Refused):
    """The recorded child's identity is still live — v1 refuses and
    instructs ``abort`` first (D6's recorded leniency: adopting another
    process's child is out of scope)."""

    def __init__(self, pid: int) -> None:
        super().__init__("SessionLive")
        self.pid = pid

    def detail(self) -> dict[str, object]:
        return {"pid": self.pid}


class NotDocsOnly(Refused):
    """``--compressed`` ran against a chunk the dispatch plan does not
    mark docs-only (exit 3; raised before any run row exists — nothing
    was changed, the exit-3 contract)."""

    def __init__(self, chunk: int) -> None:
        super().__init__("NotDocsOnly")
        self.chunk = chunk

    def detail(self) -> dict[str, object]:
        return {"chunk": self.chunk}


# --- small helpers ---


def _read_plan(plan_path: Path) -> str:
    try:
        return plan_path.read_text(encoding="utf-8")
    except OSError as error:
        raise Tooling("the dispatch plan is unreadable") from error


def _plan_sha256(plan_text: str) -> str:
    return hashlib.sha256(plan_text.encode()).hexdigest()


def _chunk_of(parsed: ParsedDispatchPlan, chunk_number: int) -> ParsedChunk:
    for chunk in parsed.chunks:
        if chunk.number == chunk_number:
            return chunk
    raise Usage(f"chunk {chunk_number} is not in the parsed plan")


def _outcome_of(run: Run, *, pr_url: str | None = None) -> DispatchOutcome:
    if run.state is RunState.DONE:
        verdict = Verdict.COMPLETED
    elif run.state is RunState.ABORTED:
        verdict = Verdict.ABORTED
    elif run.state is RunState.READY_FOR_MERGE:
        verdict = Verdict.PARKED
    elif run.state is RunState.FAILED:
        verdict = Verdict.FAILED
    else:
        verdict = Verdict.PENDING
    return DispatchOutcome(
        run_id=run.run_id,
        state=run.state,
        verdict=verdict,
        pr=run.pr,
        pr_url=pr_url,
        error_reason=run.error_reason,
    )


def _fail(seams: Seams, run_id: str, reason: str) -> DispatchOutcome:
    run = apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run_id,
        event=DispatchEvent(DispatchEventKind.FAIL, reason=reason),
    )
    return _outcome_of(run)


#: The retry bound the walk's touch points exhaust at (the wrapper
#: helper and the client share GhPolicy's defaults; the walk injects no
#: override), recorded in each park NOTE's attempts field (#2465 D4).
_PARK_ATTEMPTS = GhPolicy().max_attempts

#: The conflict-lag bound (chunk 14, review; the progress signal is
#: the 2027-01-01 conflict-only reconcile's): GitHub's mergeStateStatus
#: lags its own refs for a while after every push, and a wedged
#: mergeability computation can hold BEHIND/DIRTY for minutes. A cycle
#: whose reconcile finds no conflict and whose watch still reports
#: conflict makes NO progress (nothing was rebased — the non-strict
#: walk rebases nothing); after this many consecutive such cycles the
#: walk parks at WATCHING (resumable — the count restarts per pass)
#: instead of spinning on the API unbounded. A cycle whose reconcile
#: DID find a conflict is the progress cycle (the fixup round took
#: over) and resets the count.
_CONFLICT_LAG_PARK = 20

#: The red-main wait (2027-01-01 non-strict policy, plan §5.3): the
#: post-merge CI run on ``main`` is the authority for the integrated
#: result, so a ``MainRed`` refusal is a bounded wait, never a
#: failure — the walk notes the deciding run, sleeps this long through
#: the injected sleeper, re-enters the watch and polls again; after
#: :data:`MAIN_RED_POLL_LIMIT` consecutive polls it parks as pending
#: (exit 2) so ``dispatch resume`` continues it later. 24 polls of
#: 300 s is the two-hour bound; a ``ci-fix`` PR merges through without
#: waiting.
MAIN_RED_POLL_SECONDS = 300
MAIN_RED_POLL_LIMIT = 24


def _park_transport(
    seams: Seams, run_id: str, *, touch: str, attempts: int, reason: str = "transport"
) -> DispatchOutcome:
    """The park (D4, #2465; the conflict-lag bound shares the shape):
    a touch point that cannot proceed leaves the row in its state — no
    transition, no ``force_state``, no ledger surgery; exactly one NOTE
    ``dispatch.park`` event records the trail (the reason, the arm's
    touch token, the exhausted bound) and the typed pending outcome ends
    the verb (exit 2 through the CLI's verdict mapping). The outcome's
    URL read is lenient: a park's URL is garnish, never the walk."""
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.park", "reason": reason, "touch": touch, "attempts": attempts},
        run_id=run_id,
    )
    run = _require_row(seams, run_id)
    url = _pull_url_lenient(seams, run.pr) if run.pr is not None else None
    return _outcome_of(run, pr_url=url)


def _pull_url_lenient(seams: Seams, pr: int) -> str | None:
    """The URL read that feeds an OUTCOME (row 18 of the touch-point
    table): a transport failure reads as no URL — it never affects the
    walk. Used only where the read feeds an outcome, never where it
    feeds the walk."""
    try:
        return pull_get(seams.client, pr).url
    except Transport:
        return None


def _worktree_of(run: Run) -> Path:
    if run.worktree is None:
        raise Tooling("the run row names no worktree")
    return Path(run.worktree)


def _pr_of(run: Run) -> int:
    if run.pr is None:
        raise Tooling("the run row names no PR")
    return run.pr


def _marker_wrapped(kind: str, text: str) -> str:
    """The chunk-7 marker idiom — the same spelling
    ``prompts.assemble`` wraps its parts in."""
    return f"<<<{kind}\n{text}\n{kind}>>>"


def _fixup_prompt(*, bundle_text: str, pr_url: str) -> str:
    """The fixup agent's prompt (plan §11.5): the discipline preamble,
    then the chunk-7 fixup template rendered with the bundle's dossier
    text and the PR URL. The scope line is the template's own — data,
    cited, never restated by tests (no text assertions)."""
    template = load("fixup.md").format(bundle=bundle_text, pr_url=pr_url)
    parts = (
        _marker_wrapped(KIND_DISCIPLINE, render_discipline()),
        _marker_wrapped(KIND_FAILURE_BUNDLE, template),
    )
    return "\n\n".join(parts)


def _evidence_text(report: StageReport) -> str:
    """The stage-2 hand-off block's forwarded fields, verbatim in
    content (design §13; docs/agent_dispatch.org §3)."""
    gate_lines = "\n".join(
        f"  - {{cmd: {gate.cmd}, exit: {gate.exit}, passed: {gate.passed}, failed: {gate.failed}}}"
        for gate in report.gates
    )
    tests = (
        str(report.tests_added)
        if isinstance(report.tests_added, int)
        else "[" + ", ".join(report.tests_added) + "]"
    )
    goldens = "[" + ", ".join(report.goldens_touched) + "]"
    deviations = "[" + ", ".join(report.deviations) + "]"
    return (
        f"gates:\n{gate_lines}\ntests_added: {tests}\n"
        f"goldens_touched: {goldens}\ndeviations: {deviations}"
    )


def _landed_text(seams: Seams, run: Run) -> str:
    """The LANDED_STATE digest (plan §6): the landed commit subjects and
    the clean-tree fact."""
    runner = seams.runner
    worktree = _worktree_of(run)
    subjects = runner.run(["git", "-C", str(worktree), "log", "--format=%s", "origin/main..HEAD"])
    lines = subjects.stdout.decode(errors="replace").splitlines()
    status = runner.run(["git", "-C", str(worktree), "status", "--porcelain"])
    clean = status.returncode == 0 and status.stdout.strip() == b""
    facts = [f"landed commits: {len(lines)}"] + [f"- {line}" for line in lines]
    facts.append("tree clean" if clean else "tree dirty")
    return "\n".join(facts)


# --- the agent stage ---


def _run_agent(
    seams: Seams,
    run: Run,
    *,
    stage: int,
    attempt: int,
    kind: str,
    prompt: str,
    session_id: str | None = None,
    resume_session: bool = False,
) -> AgentExit:
    """Spawn (or resume) one agent child; the pid triple is recorded
    BEFORE the wait (D8). The blocking wait is P3-sanctioned."""
    roster = roster_for(kind, seams.roster_variants)
    worktree = _worktree_of(run)
    if resume_session and session_id:
        handle = seams.agent_runner.resume(
            session_id,
            prompt,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=roster.model,
            variant=roster.variant,
            run_id=run.run_id,
        )
    else:
        handle = seams.agent_runner.spawn(
            prompt,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=roster.model,
            variant=roster.variant,
            run_id=run.run_id,
        )
    identity = handle.identity
    record_spawn(
        seams.ledger,
        run_id=run.run_id,
        stage=stage,
        attempt=attempt,
        agent_kind=kind,
        model=roster.model,
        session_id=session_id,
        pid=handle.pid,
        boot_id=identity.boot_id if identity is not None else None,
        startticks=identity.startticks if identity is not None else None,
        clock=seams.clock,
    )
    exit_ = handle.wait()
    row = latest_stage_run(seams.ledger, run.run_id, stage)
    if row is not None:
        record_exit(
            seams.ledger,
            row.id,
            exit_code=exit_.exit_code,
            usage=exit_.usage,
            transcript_path=exit_.transcript_path,
            clock=seams.clock,
        )
    return exit_


def _next_attempt(seams: Seams, run_id: str, stage: int) -> int:
    row = latest_stage_run(seams.ledger, run_id, stage)
    return (row.attempt + 1) if row is not None else 1


def _persist_stage2_evidence(seams: Seams, run_id: str, attempt: int, report: StageReport) -> None:
    """Spill the stage-2 block's forwarded fields beside the transcript
    so stage 3's prompt carries them verbatim and a resume can re-read
    them (the §3 evidence handoff is data, not memory)."""
    run_dir = seams.home / "runs" / run_id
    run_dir.mkdir(parents=True, exist_ok=True)
    path = run_dir / f"stage2-{attempt}-evidence.txt"
    path.write_text(_evidence_text(report), encoding="utf-8")
    row = latest_stage_run(seams.ledger, run_id, 2)
    if row is not None:
        set_stage_report_path(seams.ledger, row.id, str(path))


def _stage2_evidence(seams: Seams, run_id: str) -> str | None:
    row = latest_stage_run(seams.ledger, run_id, 2)
    if row is None or row.report_path is None:
        return None
    try:
        return Path(row.report_path).read_text(encoding="utf-8")
    except OSError:
        return None


def _log_stage_retry(
    seams: Seams,
    *,
    run_id: str,
    stage: int,
    attempt: int,
    death: AgentDeath,
    outcome: str,
    next_attempt: int | None = None,
    retries: int | None = None,
) -> None:
    """Log one ``dispatch.stage_retry`` NOTE per retry decision
    (stage-retry plan D6): ``outcome`` is ``"respawn"`` or ``"exhausted"``."""
    data: dict[str, object] = {
        "verb": "dispatch.stage_retry",
        "outcome": outcome,
        "stage": stage,
        "attempt": attempt,
        "death": death.kind.value,
        "detail": death.detail,
        "max_retries": STAGE_RETRY_MAX,
    }
    if next_attempt is not None:
        data["next_attempt"] = next_attempt
    if retries is not None:
        data["retries"] = retries
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data=data,
        run_id=run_id,
        stage=stage,
    )


def _spawn_and_verify_stage(
    seams: Seams,
    run: Run,
    parsed: ParsedDispatchPlan,
    *,
    chunk_number: int,
    stage: int,
    kind: str,
    evidence: str | None,
    compressed_note: str | None,
) -> tuple[Run, int, Verification] | DispatchOutcome:
    """Enter ``STAGE*_RUNNING``, spawn the stage with bounded retry on
    classified deaths before the hand-off report (stage-retry plan
    D2-D7), and verify once a live exit reaches verification.

    A classified death with a missing report never reaches
    :func:`verify_stage`: it re-spawns fresh on the untouched lane at
    most ``STAGE_RETRY_MAX`` times per walk, or fails typed with
    ``agent_death:<kind>``."""
    run = apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.AGENT_SPAWN, stage=stage),
    )
    landed: str | None = None
    retry_note: str | None = None
    retries = 0
    while True:
        attempt = _next_attempt(seams, run.run_id, stage)
        prompt: Prompt = build_prompt(
            parsed,
            chunk=chunk_number,
            stage=stage,
            evidence=evidence,
            landed=landed,
            retry=retry_note,
            compressed_note=compressed_note,
        )
        exit_ = _run_agent(seams, run, stage=stage, attempt=attempt, kind=kind, prompt=prompt.text)
        if exit_.death is not None and report_is_missing(exit_.final_text):
            if retries >= STAGE_RETRY_MAX:
                _log_stage_retry(
                    seams,
                    run_id=run.run_id,
                    stage=stage,
                    attempt=attempt,
                    death=exit_.death,
                    outcome="exhausted",
                    retries=retries,
                )
                return _fail(seams, run.run_id, f"agent_death:{exit_.death.kind.value}")
            next_attempt = attempt + 1
            _log_stage_retry(
                seams,
                run_id=run.run_id,
                stage=stage,
                attempt=attempt,
                death=exit_.death,
                outcome="respawn",
                next_attempt=next_attempt,
            )
            retries += 1
            seams.sleeper.sleep(STAGE_RETRY_DELAY_SECONDS)
            landed = _landed_text(seams, run) if _stage_landed(seams, run, stage) else None
            retry_note = render_retry_note(
                attempt=attempt,
                death=exit_.death,
                next_attempt=next_attempt,
                max_retries=STAGE_RETRY_MAX,
            )
            continue
        facts = StageFacts(
            worktree=_worktree_of(run), branch=run.branch, final_text=exit_.final_text
        )
        verification = verify_stage(
            seams.runner, stage=stage, facts=facts, store=seams.store, clock=seams.clock
        )
        return run, attempt, verification


def _run_stage(
    seams: Seams,
    run: Run,
    parsed: ParsedDispatchPlan,
    chunk_number: int,
    stage: int,
) -> StageReport | None | DispatchOutcome:
    """One stage: prompt, transition, agent (with bounded death retry),
    verification (plan §11.2, stage-retry D9). A finding fails the run —
    typed evidence, never a crash."""
    kind = {1: "planner", 2: "implementer", 3: "reviewer"}[stage]
    evidence = _stage2_evidence(seams, run.run_id) if stage == 3 else None
    step = _spawn_and_verify_stage(
        seams,
        run,
        parsed,
        chunk_number=chunk_number,
        stage=stage,
        kind=kind,
        evidence=evidence,
        compressed_note=None,
    )
    if isinstance(step, DispatchOutcome):
        return step
    run, attempt, verification = step
    if not verification.ok:
        return _fail(
            seams,
            run.run_id,
            "verify:" + "+".join(sorted(f.kind.value for f in verification.findings)),
        )
    run = apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=stage),
    )
    if verification.report is not None:
        # Ruling Q5 (stage-1 chunk-11 plan D7): a verified report's
        # out_of_scope entries reach the tracker through the GitHub
        # layer — best-effort, failures are NOTEs, never raised.
        file_out_of_scope(
            seams.client,
            report=verification.report,
            run_id=run.run_id,
            chunk=chunk_number,
            stage=stage,
            pr=run.pr,
            ledger=seams.ledger,
            store=seams.store,
            clock=seams.clock,
        )
    if stage == 2 and verification.report is not None:
        _persist_stage2_evidence(seams, run.run_id, attempt, verification.report)
    return verification.report


def _run_compressed_stage(
    seams: Seams, run: Run, parsed: ParsedDispatchPlan, chunk_number: int
) -> StageReport | None | DispatchOutcome:
    """The compressed walk (stage-1 chunk-9 plan D8): one implementer
    stage does all three — plan committed first, then the edits, then
    the full gates, then the report. Under ruling Q5/#2461 option A no
    stage ships: the walk verifies the stage's LOCAL facts only and
    ends at STAGE2_VERIFIED — the orchestrator ships from ``_drive``'s
    ship arm (a crash between the two resumes into the ship, D6)."""
    step = _spawn_and_verify_stage(
        seams,
        run,
        parsed,
        chunk_number=chunk_number,
        stage=2,
        kind="implementer",
        evidence=None,
        compressed_note=COMPRESSED_NOTE,
    )
    if isinstance(step, DispatchOutcome):
        return step
    run, attempt, verification = step
    if not verification.ok:
        return _fail(
            seams,
            run.run_id,
            "verify:" + "+".join(sorted(f.kind.value for f in verification.findings)),
        )
    run = apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=2),
    )
    if verification.report is not None:
        # The compressed walk files ONCE here (ruling Q5, D7): the
        # stage-3 re-verification below re-reads the same report and
        # must not re-file.
        file_out_of_scope(
            seams.client,
            report=verification.report,
            run_id=run.run_id,
            chunk=chunk_number,
            stage=2,
            pr=run.pr,
            ledger=seams.ledger,
            store=seams.store,
            clock=seams.clock,
        )
        _persist_stage2_evidence(seams, run.run_id, attempt, verification.report)
    return verification.report


# --- the ship ---


def _ship_open(seams: Seams, run: Run, chunk: ParsedChunk) -> OpenOutcome:
    """The ship's compose-and-open steps (D2.1-D2.4, ruling
    Q5/#2461 option A): the body from the spilled stage-2 evidence and
    the chunk heading (the ``Closes #N`` line — the at-merge closure's
    trigger — comes from the chunk's issue), the title from the
    heading, the push mode from the remote-tracking state
    (``force-with-lease`` only when history was rewritten), then the
    existing ``pr open`` verb, unchanged — its ``ExistingPr``
    detection IS the idempotency mechanism (a re-ship after a crash or
    an agent that shipped anyway never pushes or creates twice).
    ``draft`` is always False: the unattended merge (ruling A1) needs
    a real PR."""
    worktree = _worktree_of(run)
    branch = run.branch
    if branch is None:
        raise Tooling("the run names no branch at the ship")
    evidence = _stage2_evidence(seams, run.run_id)
    if evidence is None:
        # A pre-#2461 row without a spill ships with the placeholder.
        evidence = "No stage-2 evidence spill was found for this run."
    closes = f"Closes #{chunk.issue_number}" if chunk.issue_number is not None else ""
    summary = f"Chunk {chunk.number} — {chunk.title}."
    title = chunk.title if chunk.issue_number is None else f"{chunk.title} (#{chunk.issue_number})"
    body_text = render_pr_body(summary=summary, closes_lines=closes, evidence=evidence)
    body_path = seams.home / "runs" / run.run_id / "pr-body.md"
    body_path.parent.mkdir(parents=True, exist_ok=True)
    body_path.write_text(body_text, encoding="utf-8")
    return pr_open(
        seams.client,
        seams.runner,
        worktree,
        title=title,
        body_path=body_path,
        draft=False,
        push_mode=push_mode_of(seams.runner, worktree, branch),
    )


def _ship(seams: Seams, run: Run, chunk: ParsedChunk) -> DispatchOutcome | None:
    """The orchestrator ships (D2): compose, push, open, then verify
    the PR facts fresh — never trust the create. Any ``HarnessError``
    from the compose/push/create steps fails the run typed
    (``ship:<Error>``; the wildcard FAIL row, #2460, lands it from the
    verified states — the trial's crash is now this typed failure);
    PR-facts findings after an open fail the run as ``verify:...``. No
    retry inside the step: the fixup loop and ``dispatch resume`` are
    the retry surfaces. ``None`` means the ship verified and the row
    sits at PR_OPEN."""
    try:
        opened = _ship_open(seams, run, chunk)
    except Transport:
        return _park_transport(seams, run.run_id, touch="ship", attempts=_PARK_ATTEMPTS)
    except HarnessError as error:
        return _fail(seams, run.run_id, f"ship:{type(error).__name__}")
    facts = StageFacts(worktree=_worktree_of(run), branch=run.branch, final_text=None)
    try:
        verification = verify_pr_facts(seams.runner, facts=facts, client=seams.client)
    except Transport:
        return _park_transport(seams, run.run_id, touch="ship", attempts=_PARK_ATTEMPTS)
    if not verification.ok:
        return _fail(
            seams,
            run.run_id,
            "verify:" + "+".join(sorted(f.kind.value for f in verification.findings)),
        )
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.ship", "outcome": type(opened).__name__, "pr": opened.number},
        run_id=run.run_id,
    )
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=3),
    )
    return None


# --- admission, prepare, milestone ---


def _admit_and_prepare(seams: Seams, run: Run, chunk: ParsedChunk, spec: RunSpec) -> None:
    """Admission (waits through the injected sleeper, fails typed),
    ``wt create`` + ``prewarm`` through chunk 4's guarded code, the
    milestone ensure-and-assign (D15), then ``prepare_done``."""
    run_id = run.run_id
    try:
        wait_for_admission(
            seams.ledger,
            clock=seams.clock,
            sleeper=seams.sleeper,
            main_checkout=seams.main_checkout,
            runner=seams.runner,
            scratch_dir=seams.scratch_dir,
            meminfo_path=seams.meminfo_path,
            proc_root=seams.proc_root,
        )
    except Refused as refused:
        _fail(seams, run_id, "doctor" if refused.reason == "DoctorFloor" else "admission_refused")
        raise
    except MemInfoUnreadable:
        _fail(seams, run_id, "meminfo_unreadable")
        raise
    except AdmissionTimeout:
        _fail(seams, run_id, "admission_timeout")
        raise
    try:
        created = create(
            seams.main_checkout,
            chunk.branch,
            parent=seams.main_checkout.parent,
            runner=seams.runner,
            leases_home=seams.home,
            clock=seams.clock,
            store=seams.store,
            scratch_dir=seams.scratch_dir,
            run_id=run_id,
            target_env=seams.target_env,
        )
    except HarnessError:
        _fail(seams, run_id, "prepare")
        raise
    run = update_run(
        seams.ledger,
        run_id,
        branch=chunk.branch,
        worktree=str(created.path),
        target_dir=str(created.target_dir),
    )
    warm = prewarm(
        seams.main_checkout,
        chunk.branch,
        runner=seams.runner,
        clock=seams.clock,
        store=seams.store,
        target_env=seams.target_env,
        run_id=run_id,
    )
    if not isinstance(warm, AlreadyWarm):
        # A build that failed or overran its budget is recorded (the
        # prewarm verb's own event carries it) and never blocks the run:
        # stage 2's gates are the oracle, the warm mark an optimization.
        log_run_event(
            seams.ledger,
            seams.store,
            seams.clock,
            kind=EventKind.NOTE,
            data={"verb": "dispatch.prewarm", "outcome": type(warm).__name__},
            run_id=run_id,
        )
    if spec.milestone is not None:
        _ensure_milestone(seams, run, spec.milestone, chunk)
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run_id,
        event=DispatchEvent(DispatchEventKind.PREPARE_DONE),
    )


def _ensure_milestone(seams: Seams, run: Run, title: str, chunk: ParsedChunk) -> None:
    """D15: ensure the milestone exists (idempotent by title), assign it
    only to the chunk issue when it has none (operator amendment
    2026-12-29)."""
    milestone_create(seams.client, title)
    if chunk.issue_number is None:
        log_run_event(
            seams.ledger,
            seams.store,
            seams.clock,
            kind=EventKind.NOTE,
            data={"verb": "dispatch.milestone", "note": "chunk heading names no issue"},
            run_id=run.run_id,
        )
        return
    issue = issue_get(seams.client, chunk.issue_number)
    if issue.milestone is None:
        issue_milestone_set(seams.client, chunk.issue_number, title)
        return
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={
            "verb": "dispatch.milestone",
            "note": "issue already carries a milestone",
            "issue": issue.number,
        },
        run_id=run.run_id,
    )


# --- the watch and the fixup loop ---


def _lane_head(seams: Seams, run: Run) -> str:
    """The lane's HEAD through the runner — the same real, local child
    ``_record_pr_facts`` pins from (chunk 14, D3)."""
    head = seams.runner.run(["git", "-C", str(_worktree_of(run)), "rev-parse", "HEAD"])
    return head.stdout.decode(errors="replace").strip()


def _repin_verified_head(seams: Seams, run_id: str, *, source: str, new: str) -> None:
    """The walk-own re-pin (chunk 14, D3/D11): ``verified_sha`` is the
    head the WALK itself last put on the PR — the ship's push and a
    fixup round's push — and each producer re-pins through this one
    write-and-NOTE helper behind ITS OWN gate at its call site (the
    fixup round's push-success gate; the 2027-01-01 conflict-only
    reconcile performs no rebase, so it is no longer a producer). One
    NOTE ``dispatch.repin`` records the act with its ``source``;
    ``from`` is the row's last pin."""
    run = _require_row(seams, run_id)
    update_run(seams.ledger, run_id, verified_sha=new)
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.repin", "source": source, "from": run.verified_sha, "to": new},
        run_id=run_id,
    )


def _reconcile_base(seams: Seams, run_id: str) -> DispatchOutcome | Literal["skip", "uptodate"]:
    """The base reconcile at the top of the WATCHING arm (the
    2027-01-01 non-strict policy, plan §5.2 — superseding chunk-14
    D1-D4's rebase-at-every-entry): ONE checked, retried ``status
    --json`` read through the existing wrapper, and the walk rebases
    NOTHING. With "require branches to be up to date before merging"
    OFF, a PR that is merely behind needs no rebase and no re-run, so
    any ``mergeStateStatus`` other than ``DIRTY`` (CLEAN, BLOCKED,
    BEHIND, UNKNOWN, ...) falls through to the watch in the same pass,
    the ``dispatch.rebase`` NOTE recording the skipped rebase. Only a
    CONFLICTING base routes to the fixup round through the table's
    conflict row — exactly the route a ``RebaseConflict`` used to take.
    Stacked branches (a lane still carrying an already-landed
    upstream's commits) are OUT of scope here: they are not detected,
    and ``harness git rebase-stack`` stays the manual tool.

    A transport failure parks at ``WATCHING`` with chunk-13's exact
    semantics (touch ``reconcile`` — the rebase child's park,
    inherited); a usage/tooling exit fails typed, as the rebase
    child's did. Returns the typed outcome (the arm returns it),
    ``"skip"`` (the conflict event moved the row to ``FIXUP_RUNNING``;
    the loop re-reads), or ``"uptodate"`` (the arm falls through to
    the watch in the same pass — the conflict-lag bound's no-progress
    signal)."""
    run = _require_row(seams, run_id)
    try:
        result = pr_status(
            seams.runner,
            seams.script,
            _pr_of(run),
            store=seams.store,
            clock=seams.clock,
            sleeper=seams.sleeper,
        )
    except Transport:
        return _park_transport(seams, run_id, touch="reconcile", attempts=_PARK_ATTEMPTS)
    except HarnessError:
        return _fail(seams, run_id, "reconcile_failed")
    if result.status.merge_state_status == "DIRTY":
        # The one conflict route: the fixup round takes over through
        # the table's conflict row (D1 — no new row).
        apply_transition(
            seams.ledger,
            store=seams.store,
            clock=seams.clock,
            run_id=run_id,
            event=DispatchEvent(DispatchEventKind.WATCH_OUTCOME, outcome="conflict"),
        )
        return "skip"
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.rebase", "outcome": "skipped_non_strict"},
        run_id=run_id,
    )
    return "uptodate"


def _watch_required(seams: Seams, run: Run) -> tuple[str, ...]:
    """The ruleset's required contexts, the watch's filter (#2521): the
    checks the ruleset does not require are advisory — a red or pending
    one neither fails the watch nor holds it. An unreadable ruleset is
    NOT a park: the filter falls back to empty — unknown requirements,
    every check deciding, the pre-#2521 behaviour — under a NOTE, and
    the merge verb's own live ruleset read still guards the merge."""
    try:
        return required_contexts(seams.client)
    except Transport:
        log_run_event(
            seams.ledger,
            seams.store,
            seams.clock,
            kind=EventKind.NOTE,
            data={"verb": "dispatch.watch", "required_contexts": "unknown"},
            run_id=run.run_id,
        )
        return ()


def _watch_event(seams: Seams, run: Run) -> DispatchEvent:
    """One blocking ``pr watch`` child (P3); the typed outcome becomes
    the watch_outcome event. The conflict outcome (BehindOrDirty — main
    moved under the watch) applies NO transition (chunk 14, D6): only
    the trail NOTE ``dispatch.watch_event`` records the fact here, and
    the arm ``continue``s — the re-entered WATCHING arm's reconcile
    re-reads the base and routes a ``DIRTY`` state to the fixup round
    (the 2027-01-01 conflict-only reconcile; nothing is rebased). A
    green watch with FAILed advisory checks is green — the NOTE
    ``dispatch.watch`` names them (#2521)."""
    outcome = pr_wait(
        seams.runner,
        seams.script,
        _pr_of(run),
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
        required=_watch_required(seams, run),
    )
    if isinstance(outcome, Green):
        if outcome.advisory_failed:
            log_run_event(
                seams.ledger,
                seams.store,
                seams.clock,
                kind=EventKind.NOTE,
                data={
                    "verb": "dispatch.watch",
                    "outcome": "green",
                    "advisory_failed": list(outcome.advisory_failed),
                },
                run_id=run.run_id,
            )
        return DispatchEvent(DispatchEventKind.WATCH_OUTCOME, outcome="green")
    if isinstance(outcome, Failing):
        return DispatchEvent(DispatchEventKind.WATCH_OUTCOME, outcome="failing")
    if isinstance(outcome, BehindOrDirty):
        log_run_event(
            seams.ledger,
            seams.store,
            seams.clock,
            kind=EventKind.NOTE,
            data={
                "verb": "dispatch.watch_event",
                "outcome": "conflict",
                "merge_state": outcome.merge_state,
            },
            run_id=run.run_id,
        )
        return DispatchEvent(DispatchEventKind.WATCH_OUTCOME, outcome="conflict")
    if isinstance(outcome, PendingTimeout):
        return DispatchEvent(
            DispatchEventKind.WATCH_OUTCOME, outcome="timeout", reason="watch_timeout"
        )
    if isinstance(outcome, PrClosed):
        return DispatchEvent(DispatchEventKind.FAIL, reason="pr_closed")
    raise Tooling("unhandled watch outcome")  # pragma: no cover


def _fixup_task(seams: Seams, run: Run) -> Literal["bundle", "rebase"]:
    """The fixup round's task, re-derived from fresh PR facts (P6):
    failed checks mean the bundle task; behind/dirty with none failed
    means the rebase task (the child's own classification). The verdict
    is the REQUIRED checks' (#2521): a red advisory check beside a
    conflicting base reads as the rebase task, not the bundle."""
    result = pr_status(
        seams.runner,
        seams.script,
        _pr_of(run),
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
        required=_watch_required(seams, run),
    )
    if result.status.counts.failed > 0:
        return "bundle"
    return "rebase"


#: The rebase task's dossier (plan §11.5): the fixer's instruction
#: when the branch conflicts with main and no bundle applies.
_REBASE_DOSSIER = (
    "The branch conflicts with main; resolve the rebase"
    " conflict — the orchestrator pushes the round's commits"
    " with --force-with-lease after the gates verify clean."
)


def _dossier_text(
    seams: Seams,
    run: Run,
    pr: int,
    task: Literal["bundle", "rebase"],
    *,
    brief: str | None,
) -> str:
    """The fixer's dossier for one round: the failure bundle or the
    rebase sentence, prefixed with the queue ejection's brief when the
    round follows one (D8)."""
    if task == "bundle":
        bundle = pr_bundle(
            seams.client,
            seams.runner,
            seams.script,
            pr,
            home=seams.home,
            store=seams.store,
            clock=seams.clock,
            run_id=run.run_id,
        )
        base_text = bundle.bundle_path.read_text(encoding="utf-8")
    else:
        base_text = _REBASE_DOSSIER
    return f"{brief}\n\n{base_text}" if brief is not None else base_text


def _fixup_round(seams: Seams, run: Run) -> bool:
    """One bounded fixup attempt (plan §11.5): the task's dossier, the
    fixer spawn, the package gates re-run, then the orchestrator's own
    push (D7, ruling Q5/#2461 — the fixer cannot push under the deny
    list): ``--force-with-lease``, always, against the open PR's
    branch. ``True`` when the round pushed clean; a push failure fails
    the run typed (``fixup:<Error>``) and returns False. The bound is
    checked by the caller. A round that follows a queue ejection takes
    the queue's evidence instead of reading the PR's own (green)
    checks (D8)."""
    ejected = ejection_fixup(get_entry(seams.ledger, run.pr) if run.pr is not None else None)
    worktree = _worktree_of(run)
    pr = _pr_of(run)
    branch = run.branch
    if branch is None:
        raise Tooling("the run names no branch in a fixup round")
    brief: str | None = None
    if ejected is not None:
        task, brief = ejected
    else:
        task = _fixup_task(seams, run)
    bundle_text = _dossier_text(seams, run, pr, task, brief=brief)
    pull = pull_get(seams.client, pr)
    prompt = _fixup_prompt(bundle_text=bundle_text, pr_url=pull.url or "")
    run = increment_fixup_attempts(seams.ledger, run.run_id)
    exit_ = _run_agent(
        seams,
        run,
        stage=FIXUP_STAGE_MARKER,
        attempt=run.fixup_attempts,
        kind="fixer",
        prompt=prompt,
    )
    outcomes = run_package_gates(
        seams.runner, harness_dir=worktree / "harness", store=seams.store, clock=seams.clock
    )
    clean = exit_.exit_code == 0 and all(outcome.exit_code == 0 for outcome in outcomes)
    if clean:
        try:
            push_branch(
                seams.runner,
                worktree,
                branch,
                force_lease=True,
                store=seams.store,
                clock=seams.clock,
                sleeper=seams.sleeper,
            )
        except Transport:
            raise
        except HarnessError as error:
            _fail(seams, run.run_id, f"fixup:{type(error).__name__}")
            return False
        # D11 (chunk 14): the fixup push is a walk-own push — it re-pins
        # the verified head BEFORE the dispatch.fixup NOTE, gated on the
        # lane head differing from the row's last pin only (reaching
        # this point means the walk's own push just succeeded; a failed
        # push never reaches this read). The row then re-enters
        # watching, where the merge guard evaluates at the pinned head.
        head = _lane_head(seams, run)
        if head != run.verified_sha:
            _repin_verified_head(seams, run.run_id, source="fixup", new=head)
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.fixup", "attempt": run.fixup_attempts, "clean": clean},
        run_id=run.run_id,
    )
    return clean


# --- the merge and the finish ---


def _reenter_watching(seams: Seams, run_id: str, note: str) -> None:
    """The reconciliation re-entry (design §13): the merge call already
    happened or main moved under it — the table has no MERGING→WATCHING
    edge on purpose; the reconciliation writer puts the ledger back."""
    force_state(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run_id,
        target=RunState.WATCHING,
        event_note=note,
    )


def _merge(seams: Seams, run: Run) -> None:
    """The ONLY merge call under ``dispatch/`` (the grep-law): chunk 5's
    guarded ``pr_merge`` — never past a failing or pending check, never
    a second argv after a guard refusal. A stale-base refusal
    (``MergeStateNotClean``) re-enters watching ONLY (chunk 14, D5):
    the reconcile at the arm's top re-reads the base — conflict-only
    under the 2027-01-01 non-strict policy — and routes a ``DIRTY``
    state to the fixup round through the table's conflict row. A
    red-``main`` refusal (``MainRed``) is NEVER a ``_fail``: it passes
    through to the MERGING arm, which owns the bounded wait (note,
    injected sleep, re-enter the watch — plan §5.3). An unconfirmed
    merge re-enters watching (the merge was accepted). The loop
    re-reads the row, so the walk continues from wherever the row now
    sits."""
    pr = _pr_of(run)
    try:
        outcome = pr_merge(
            seams.client,
            seams.runner,
            seams.script,
            pr,
            verified_sha=run.verified_sha or "",
            sleeper=seams.sleeper,
            clock=seams.clock,
            store=seams.store,
        )
    except MergeStateNotClean:
        # D5 (chunk 14): main moved under the merge — re-enter watching
        # only; the reconcile re-reads the base. No inline rebase here:
        # the old duplicated mechanism (two rebase sites, NEITHER
        # re-pinning) was the bug's root.
        _reenter_watching(seams, run.run_id, "merge_rebase_reenter")
        return
    except MainRed:
        # The non-strict policy's red-main guard (plan §5.3): the wait
        # is the MERGING arm's, so the typed refusal must not land in
        # the generic refusal arm below — pass it through unfailed.
        raise
    except WatchTimedOut:
        _reenter_watching(seams, run.run_id, "merge_unconfirmed_reenter")
        return
    except Transport:
        # The snapshot's, the reconciliation's or the confirmation's
        # transport parks at MERGING (rows 12-14) — a transport failure
        # is never typed as a refusal.
        raise
    except HarnessError as error:
        # The typed guard's name rides the error object in hand (E4,
        # #2465): the client's refusal event never mirrors into the
        # ledger, so the old _last_guard_name scan could only ever
        # yield the generic "guard" fallback — the caught variant is
        # the honest source.
        _fail(seams, run.run_id, f"merge_refused:{type(error).__name__}")
        return
    if not outcome.merged:
        _fail(seams, run.run_id, "merge_unconfirmed")
        return
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.MERGE_CONFIRMED),
    )


def _finish_flow(seams: Seams, run: Run) -> DispatchOutcome:
    """``dispatch finish`` (plan §11.7) and the run path's own tail:
    watch-merge confirms, the at-merge closures run through the GitHub
    layer (evidence first), the guarded teardown through chunk 4's
    code."""
    pr = _pr_of(run)
    outcome = pr_watch_merge(
        seams.client,
        pr,
        interval_seconds=60,
        timeout_seconds=600,
        sleeper=seams.sleeper,
        clock=seams.clock,
    )
    if run.state is RunState.READY_FOR_MERGE:
        if not outcome.merged:
            # Still open: the run waits parked (typed PENDING, exit 2).
            return _outcome_of(run, pr_url=_pull_url_lenient(seams, pr))
        apply_transition(
            seams.ledger,
            store=seams.store,
            clock=seams.clock,
            run_id=run.run_id,
            event=DispatchEvent(DispatchEventKind.MERGE_CONFIRMED),
        )
    elif not outcome.merged:
        return _fail(seams, run.run_id, "merge_unconfirmed")
    pull = pull_get(seams.client, pr)
    run_closures(
        seams.client,
        pr=pr,
        pr_url=pull.url or "",
        merge_sha=outcome.merge_commit_sha or "",
        run_id=run.run_id,
    )
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.FINISH_START),
    )
    _teardown_run(seams, _require_row(seams, run.run_id))
    return _outcome_of(_require_row(seams, run.run_id), pr_url=pull.url)


def _release_own_lease(seams: Seams, run: Run) -> None:
    """Release the run's own lease ticket before the guarded teardown —
    ``create`` minted it for THIS run; releasing one's own ticket is not
    stealing from a live holder (#1110)."""
    if run.branch is None:
        return
    slug = resolve_slug(seams.main_checkout, run.branch, seams.runner, env=seams.target_env)
    path = lease_path(seams.home, slug)
    try:
        path.unlink(missing_ok=True)
    except OSError:
        return
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.finish", "note": "lease released", "slug": slug},
        run_id=run.run_id,
    )


def _teardown_run(seams: Seams, run: Run) -> None:
    """The ONLY removal: chunk 4's guarded ``teardown`` (twice-evaluated
    guards included). A guard refusal is a typed failure — resumable."""
    if run.worktree is None:
        return
    try:
        _release_own_lease(seams, run)
        teardown(
            seams.main_checkout,
            Path(run.worktree),
            parent=seams.main_checkout.parent,
            runner=seams.runner,
            leases_home=seams.home,
            proc_root=seams.proc_root,
            store=seams.store,
            clock=seams.clock,
            run_id=run.run_id,
            pr=run.pr,
        )
    except HarnessError as error:
        _fail(seams, run.run_id, f"teardown:{type(error).__name__}")
        return
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.TEARDOWN_DONE),
    )


# --- the drive loop ---


def _drive(
    seams: Seams, run_id: str, parsed: ParsedDispatchPlan, chunk: ParsedChunk, spec: RunSpec
) -> DispatchOutcome:
    """The state-driven loop: every iteration reads the row fresh, acts
    per state, transitions before the effect, and returns only on a
    walk end (terminal or the --no-merge park)."""
    conflict_lag = 0
    main_red_polls = 0
    queue_polls = 0
    while True:
        run = _require_row(seams, run_id)
        state = run.state
        if state in TERMINAL_STATES:
            return _outcome_of(run)
        if state is RunState.READY_FOR_MERGE and (run.no_merge or spec.no_merge):
            url = _pull_url_lenient(seams, run.pr) if run.pr is not None else None
            return _outcome_of(run, pr_url=url)
        if state is RunState.ADMITTED:
            try:
                _admit_and_prepare(seams, run, chunk, spec)
            except Transport:
                # The precedent arm gains the typed trail (D3 row 17):
                # the milestone reads/writes park with the NOTE instead
                # of the silent PENDING.
                return _park_transport(seams, run_id, touch="milestone", attempts=_PARK_ATTEMPTS)
            except HarnessError:
                return _outcome_of(_require_row(seams, run_id))
            continue
        if state is RunState.STAGE3_VERIFIED or (
            state is RunState.STAGE2_VERIFIED and run.compressed
        ):
            # The ship arm BEFORE the stage arm (D4.7 — the order
            # matters: a compressed STAGE2_VERIFIED must never reach the
            # stage arm's STAGE2_VERIFIED -> 3 mapping). A crash
            # mid-ship leaves the row at a verified state; a resume
            # re-ships idempotently (pr open's ExistingPr detection).
            shipped = _ship(seams, run, chunk)
            if shipped is not None:
                return shipped
            continue
        if state in (RunState.PREPARED, RunState.STAGE1_VERIFIED, RunState.STAGE2_VERIFIED):
            # One stage per iteration; the loop re-reads the row, so the
            # next verified state drives the next stage — and a resume
            # parked at a verified state skips the finished ones (§6).
            stage = {
                RunState.PREPARED: 1,
                RunState.STAGE1_VERIFIED: 2,
                RunState.STAGE2_VERIFIED: 3,
            }[state]
            result = (
                _run_compressed_stage(seams, run, parsed, chunk.number)
                if state is RunState.PREPARED and run.compressed
                else _run_stage(seams, run, parsed, chunk.number, stage)
            )
            if isinstance(result, DispatchOutcome):
                return result
            continue
        if state is RunState.PR_OPEN:
            _record_pr_facts(seams, run_id, chunk)
            apply_transition(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                event=DispatchEvent(DispatchEventKind.WATCH_START),
            )
            continue
        if state in (RunState.STAGE1_RUNNING, RunState.STAGE2_RUNNING, RunState.STAGE3_RUNNING):
            # The forward path never enters a running stage from
            # outside — only the resume reconciliation does (§6).
            raise Tooling(f"run {run_id} sits in {state.value} without a resume")
        if state is RunState.WATCHING:
            # Every entry reconciles with the base before any watch
            # child — the arm-top step is the only door to the watch,
            # so it cannot be skipped. Conflict-only under the
            # 2027-01-01 non-strict policy: the reconcile is one status
            # read; only DIRTY routes to the fixup round.
            reconciliation = _reconcile_base(seams, run_id)
            if isinstance(reconciliation, DispatchOutcome):
                return reconciliation
            if reconciliation == "skip":
                # The conflict event moved the row to FIXUP_RUNNING: the
                # fixup round is walk progress — the lag count and the
                # red-main poll count restart.
                conflict_lag = 0
                main_red_polls = 0
                continue
            try:
                event = _watch_event(seams, run)
            except Transport:
                return _park_transport(seams, run_id, touch="watch", attempts=_PARK_ATTEMPTS)
            if event.outcome == "conflict":
                # D6 (chunk 14): main moved under the watch — the NOTE
                # logged by _watch_event records the fact (today's
                # inline shape recorded nothing on the happy conflict
                # path). The row stays WATCHING: the loop re-enters the
                # arm, whose reconcile re-reads the base and routes a
                # DIRTY state to the fixup round through the table's
                # conflict row. The lag bound counts the NO-progress
                # cycle only — the watch still reporting conflict while
                # the reconcile found no conflict (GitHub's
                # mergeStateStatus lagging its own refs); a cycle whose
                # reconcile DID find a conflict is the progress cycle
                # and restarts the count (review, #2472 — unbounded
                # otherwise).
                conflict_lag = conflict_lag + 1 if reconciliation == "uptodate" else 0
                if conflict_lag >= _CONFLICT_LAG_PARK:
                    return _park_transport(
                        seams,
                        run_id,
                        touch="watch",
                        attempts=conflict_lag,
                        reason="merge_state_lag",
                    )
                continue
            if event.outcome != "green":
                # A non-green watch left the red-main poll cycle (a
                # fixup detour, or a terminal outcome): the
                # consecutive-poll bound restarts.
                main_red_polls = 0
            conflict_lag = 0
            run = apply_transition(
                seams.ledger, store=seams.store, clock=seams.clock, run_id=run_id, event=event
            )
            if run.state is RunState.FAILED:
                url = _pull_url_lenient(seams, run.pr) if run.pr is not None else None
                return _outcome_of(run, pr_url=url)
            continue
        if state is RunState.FIXUP_RUNNING:
            fresh = _require_row(seams, run_id)
            if fresh.fixup_attempts >= FIXUP_MAX_ATTEMPTS:
                failed = apply_transition(
                    seams.ledger,
                    store=seams.store,
                    clock=seams.clock,
                    run_id=run_id,
                    event=DispatchEvent(
                        DispatchEventKind.FIXUP_EXHAUSTED, reason="fixup_exhausted"
                    ),
                )
                return _outcome_of(failed)
            try:
                pushed = _fixup_round(seams, fresh)
            except Transport:
                # D7: reads before the increment park WITHOUT consuming
                # an attempt; the push's transport parks with the
                # attempt consumed (the round DID spawn and re-run the
                # gates — counting it is honest).
                return _park_transport(seams, run_id, touch="fixup", attempts=_PARK_ATTEMPTS)
            if pushed:
                apply_transition(
                    seams.ledger,
                    store=seams.store,
                    clock=seams.clock,
                    run_id=run_id,
                    event=DispatchEvent(DispatchEventKind.FIXUP_PUSHED),
                )
            continue
        if state is RunState.READY_FOR_MERGE:
            apply_transition(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                event=DispatchEvent(DispatchEventKind.MERGE_START),
            )
            continue
        if state is RunState.MERGING:
            # The queue step (design D11): the step decides — in shadow
            # it never waits — and the arm acts on the typed outcome.
            # Could-not-check is the parkable class (P3); a wait sleeps
            # through the injected sleeper and is bounded by
            # QUEUE_POLL_LIMIT into the pending park (exit 2, the row
            # unchanged at MERGING, resumable). Any other outcome
            # restarts the count, like the MainRed wait below.
            try:
                step = queue_step(seams, run)
            except Transport:
                return _park_transport(seams, run_id, touch="queue", attempts=_PARK_ATTEMPTS)
            if isinstance(step, Fail):
                queue_polls = 0
                _fail(seams, run_id, step.reason)
                continue
            if isinstance(step, Ejected):
                apply_transition(
                    seams.ledger,
                    store=seams.store,
                    clock=seams.clock,
                    run_id=run_id,
                    event=DispatchEvent(DispatchEventKind.QUEUE_EJECTED, outcome=step.outcome),
                )
                queue_polls = 0
                continue
            if isinstance(step, AlreadyMerged):
                queue_polls = 0
                apply_transition(
                    seams.ledger,
                    store=seams.store,
                    clock=seams.clock,
                    run_id=run_id,
                    event=DispatchEvent(DispatchEventKind.MERGE_CONFIRMED),
                )
                continue
            if isinstance(step, Wait):
                queue_polls += 1
                seams.sleeper.sleep(QUEUE_POLL_SECONDS)
                if queue_polls >= QUEUE_POLL_LIMIT:
                    return _park_transport(
                        seams,
                        run_id,
                        touch="queue",
                        attempts=queue_polls,
                        reason="queue_wait",
                    )
                continue
            queue_polls = 0
            try:
                _merge(seams, run)
            except MainRed as red:
                # The red-main wait (2027-01-01 non-strict policy, plan
                # §5.3): NO state transition and no _fail — the refusal
                # is weather on main, not a broken run. Note the
                # deciding run, sleep through the injected sleeper, then
                # re-enter the watch so the next pass polls again (the
                # rebase-first pattern's successor). A ci-fix PR never
                # raises here — the guard bypasses for it. Bounded:
                # MAIN_RED_POLL_LIMIT consecutive polls (each one sleep)
                # end in the existing pending park (exit 2, the row
                # unchanged at MERGING) so `dispatch resume` continues
                # the walk later; any non-green watch detour restarts
                # the count.
                main_red_polls += 1
                log_run_event(
                    seams.ledger,
                    seams.store,
                    seams.clock,
                    kind=EventKind.NOTE,
                    data={
                        "verb": "dispatch.main_red",
                        "run": red.run_id,
                        "conclusion": red.conclusion,
                        "poll": main_red_polls,
                    },
                    run_id=run_id,
                )
                seams.sleeper.sleep(MAIN_RED_POLL_SECONDS)
                if main_red_polls >= MAIN_RED_POLL_LIMIT:
                    return _park_transport(
                        seams, run_id, touch="merge", attempts=main_red_polls, reason="main_red"
                    )
                _reenter_watching(seams, run_id, "main_red_reenter")
            except Transport:
                return _park_transport(seams, run_id, touch="merge", attempts=_PARK_ATTEMPTS)
            continue
        if state is RunState.MERGED:
            try:
                complete_landing(seams, run)
            except Transport:
                return _park_transport(seams, run_id, touch="queue", attempts=_PARK_ATTEMPTS)
            try:
                return _finish_flow(seams, run)
            except Transport:
                return _park_transport(seams, run_id, touch="finish", attempts=_PARK_ATTEMPTS)
        if state is RunState.FINISHING:
            _teardown_run(seams, run)
            continue
        raise Tooling(f"unhandled run state {state.value}")  # pragma: no cover


def _record_pr_facts(seams: Seams, run_id: str, chunk: ParsedChunk) -> None:
    """At PR-open: read the PR facts fresh (P6), pin ``pr`` and
    ``verified_sha`` — the merge guard's expected SHA — and record the
    run ↔ chunk ↔ issue association (the chunk_link rows the design's
    §8 table note assigns to the orchestrator)."""
    run = _require_row(seams, run_id)
    if run.branch is None:
        raise Tooling("the run names no branch at PR-open")
    pull = pull_get(seams.client, run.branch)
    head = seams.runner.run(["git", "-C", str(_worktree_of(run)), "rev-parse", "HEAD"])
    verified = head.stdout.decode(errors="replace").strip()
    update_run(seams.ledger, run_id, pr=pull.number, verified_sha=verified)
    if chunk.issue_number is not None and seams.issues_conn is not None:
        record_chunk_link(
            seams.issues_conn, run_id=run_id, chunk_id=str(chunk.number), number=chunk.issue_number
        )


def _require_row(seams: Seams, run_id: str) -> Run:
    run = get_run(seams.ledger, run_id)
    if run is None:
        raise Tooling(f"no run row for {run_id}")
    return run


def _record_crash(seams: Seams, run_id: str, error: HarnessError) -> None:
    """The crash guard (#2460 item 2): an escaping ``HarnessError``
    records ``failed`` with ``error_reason = crash:<Type>`` before the
    re-raise — the ledger never disagrees with reality. A terminal row
    already agrees, so it records nothing."""
    run = get_run(seams.ledger, run_id)
    if run is None or run.state in TERMINAL_STATES:
        return
    _fail(seams, run_id, f"crash:{type(error).__name__}")


def _drive_guarded(
    seams: Seams, run_id: str, parsed: ParsedDispatchPlan, chunk: ParsedChunk, spec: RunSpec
) -> DispatchOutcome:
    """``_drive`` behind the crash guard (#2460): a ``HarnessError``
    that escapes the loop's arms records the failure, then re-raises.
    A ``Transport`` PARKS instead (D4, #2465 — the safety net for a
    touch point the arms missed): for a program fault the truth is "the
    run is broken here" -> ``failed``; for a transport failure the
    truth is "still at the row's state, could not proceed" — the row's
    state IS the truth, and failing it would be the disagreement."""
    try:
        return _drive(seams, run_id, parsed, chunk, spec)
    except Transport:
        return _park_transport(seams, run_id, touch="unguarded", attempts=_PARK_ATTEMPTS)
    except HarnessError as error:
        _record_crash(seams, run_id, error)
        raise


def _finish_guarded(seams: Seams, run: Run) -> DispatchOutcome:
    """``_finish_flow`` behind the same guard — the finish is the walk's
    own tail; ``abort`` is deliberately unguarded (its transition is
    written first, its tail signals recorded pids only). The transport
    arm parks, exactly like the drive guard's."""
    try:
        return _finish_flow(seams, run)
    except Transport:
        return _park_transport(seams, run.run_id, touch="unguarded", attempts=_PARK_ATTEMPTS)
    except HarnessError as error:
        _record_crash(seams, run.run_id, error)
        raise


# --- the verbs ---


def run_dispatch(seams: Seams, spec: RunSpec) -> DispatchOutcome:
    """``dispatch run``: admit → prepare → the three stages → watch →
    (fixup) → ready_for_merge → merge (unless ``--no-merge``) → finish."""
    plan_text = _read_plan(spec.plan_path)
    parsed = parse_dispatch_plan(plan_text)
    if not isinstance(parsed, ParsedDispatchPlan):
        raise Tooling("the dispatch plan does not parse")
    chunk = _chunk_of(parsed, spec.chunk)
    if spec.compressed and not chunk.docs_only:
        raise NotDocsOnly(spec.chunk)
    plan_sha = _plan_sha256(plan_text)
    if spec.from_state is not None:
        run = _enter_from(seams, spec, chunk, plan_sha)
    else:
        run = get_or_create_run(
            seams.ledger,
            plan_path=str(spec.plan_path),
            plan_sha256=plan_sha,
            chunk_id=spec.chunk,
            clock=seams.clock,
        )
        # The spec's flags are run-scoped facts: a resume re-derives them
        # from the row, never from a stale argv.
        run = update_run(
            seams.ledger,
            run.run_id,
            no_merge=spec.no_merge,
            milestone=spec.milestone,
            compressed=spec.compressed,
        )
    return _drive_guarded(seams, run.run_id, parsed, chunk, spec)


def _enter_from(seams: Seams, spec: RunSpec, chunk: ParsedChunk, plan_sha: str) -> Run:
    """The ``--from <state>`` entry (plan §11): the late states need no
    prior row — the worktree resolves from the worktree list and the PR
    facts read fresh; the earlier states carry created facts a fresh row
    cannot re-derive safely, so they require one."""
    state = spec.from_state
    if state is None:  # pragma: no cover — the caller guards
        raise Usage("--from requires a state")
    if state in TERMINAL_STATES:
        raise Usage("--from refuses terminal states")
    existing = latest_run_id_for(seams.ledger, plan_sha256=plan_sha, chunk_id=spec.chunk)
    if existing is not None:
        run_id = existing
        current = _require_row(seams, run_id)
        if current.state is not state:
            force_state(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                target=state,
                event_note="from_entry",
            )
            current = _require_row(seams, run_id)
        return current
    if state not in (RunState.PR_OPEN, RunState.WATCHING, RunState.READY_FOR_MERGE):
        raise Usage("--from before pr_open requires a prior ledger row")
    run = get_or_create_run(
        seams.ledger,
        plan_path=str(spec.plan_path),
        plan_sha256=plan_sha,
        chunk_id=spec.chunk,
        clock=seams.clock,
    )
    worktree = _resolve_worktree(seams, chunk.branch)
    run = update_run(seams.ledger, run.run_id, branch=chunk.branch, worktree=str(worktree))
    pull = pull_get(seams.client, chunk.branch)
    head = seams.runner.run(["git", "-C", str(worktree), "rev-parse", "HEAD"])
    verified = head.stdout.decode(errors="replace").strip()
    run = update_run(
        seams.ledger,
        run.run_id,
        pr=pull.number,
        verified_sha=verified,
        no_merge=spec.no_merge,
    )
    if run.state is not state:
        # The fresh row sits at ADMITTED; the entry state is the
        # reconciliation's written fact (logged, never silent).
        force_state(
            seams.ledger,
            store=seams.store,
            clock=seams.clock,
            run_id=run.run_id,
            target=state,
            event_note="from_entry",
        )
        run = _require_row(seams, run.run_id)
    return run


def _resolve_worktree(seams: Seams, branch: str) -> Path:
    """The worktree for the plan heading's branch, from ``git worktree
    list`` — a missing worktree is the typed refusal, never recreated
    (the dispatch law)."""
    listing = seams.runner.run(
        ["git", "-C", str(seams.main_checkout), "worktree", "list", "--porcelain"]
    )
    if listing.returncode != 0:
        raise Tooling("git worktree list failed")
    wanted = f"refs/heads/{branch}"
    current: Path | None = None
    for line in listing.stdout.decode(errors="replace").splitlines():
        if line.startswith("worktree "):
            current = Path(line.removeprefix("worktree ").strip())
        elif (
            line.startswith("branch ")
            and current is not None
            and line.removeprefix("branch ").strip() == wanted
        ):
            return current
    raise Refused("WorktreeMissing")


def _plan_of_run(seams: Seams, run: Run) -> tuple[ParsedDispatchPlan, ParsedChunk]:
    plan_text = _read_plan(Path(run.plan_path))
    parsed = parse_dispatch_plan(plan_text)
    if not isinstance(parsed, ParsedDispatchPlan):
        raise Tooling("the dispatch plan does not parse")
    return parsed, _chunk_of(parsed, run.chunk_id)


def _spec_of_run(run: Run) -> RunSpec:
    return RunSpec(
        plan_path=Path(run.plan_path),
        chunk=run.chunk_id,
        no_merge=run.no_merge,
        milestone=run.milestone,
        compressed=run.compressed,
    )


def resume_run(seams: Seams, run_id: str) -> DispatchOutcome:
    """``dispatch resume`` (§6): reconcile the written state against the
    worktree and PR facts, then continue — verified stages are never
    re-run; a dead session with landed commits gets the LANDED_STATE
    message (resume over redo, docs/agent_dispatch.org §4)."""
    run = _require_row(seams, run_id)
    parsed, chunk = _plan_of_run(seams, run)
    state = run.state
    if state in (RunState.DONE, RunState.ABORTED):
        raise RunNotResumable(f"run is {state.value}")
    if state is RunState.FAILED:
        if run.error_reason == "watch_timeout":
            force_state(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                target=RunState.WATCHING,
                event_note="resume_reenter",
            )
        elif run.error_reason == "admission_timeout":
            force_state(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                target=RunState.ADMITTED,
                event_note="resume_reenter",
            )
        else:
            raise RunNotResumable(run.error_reason or "failed")
    elif state is RunState.MERGING:
        # Never re-issue the merge argv for a merged PR (design D11,
        # chunk-4 plan D12): if already merged, transition to MERGED;
        # otherwise (still OPEN/timed out or watch transport error) stay
        # at MERGING so _drive_guarded re-enters the arm and its queue
        # step re-evaluates instead of re-entering WATCHING.
        try:
            outcome = pr_watch_merge(
                seams.client,
                run.pr if run.pr is not None else 0,
                interval_seconds=60,
                timeout_seconds=600,
                sleeper=seams.sleeper,
                clock=seams.clock,
            )
        except (WatchTimedOut, Transport):
            outcome = None
        if outcome is not None and outcome.merged:
            apply_transition(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run_id,
                event=DispatchEvent(DispatchEventKind.MERGE_CONFIRMED),
            )
    elif state in (RunState.STAGE1_RUNNING, RunState.STAGE2_RUNNING, RunState.STAGE3_RUNNING):
        stage = {
            RunState.STAGE1_RUNNING: 1,
            RunState.STAGE2_RUNNING: 2,
            RunState.STAGE3_RUNNING: 3,
        }[state]
        _reconcile_stage(seams, _require_row(seams, run_id), parsed, chunk.number, stage)
    elif state is RunState.FINISHING:
        _reconcile_finishing(seams, run)
    return _drive_guarded(seams, run_id, parsed, chunk, _spec_of_run(run))


def _reconcile_finishing(seams: Seams, run: Run) -> None:
    """FINISHING reconciliation (§6): the closures are marker-idempotent;
    an already-removed worktree reconciles to ``teardown_done`` when the
    path is absent from the worktree list."""
    if run.worktree is None:
        return
    listing = seams.runner.run(
        ["git", "-C", str(seams.main_checkout), "worktree", "list", "--porcelain"]
    )
    registered = [
        line.removeprefix("worktree ").strip()
        for line in listing.stdout.decode(errors="replace").splitlines()
        if line.startswith("worktree ")
    ]
    if str(Path(run.worktree).resolve()) not in registered:
        apply_transition(
            seams.ledger,
            store=seams.store,
            clock=seams.clock,
            run_id=run.run_id,
            event=DispatchEvent(DispatchEventKind.TEARDOWN_DONE),
        )


def _reconcile_stage(
    seams: Seams, run: Run, parsed: ParsedDispatchPlan, chunk_number: int, stage: int
) -> None:
    """The stage-running reconciliation (§6a-d): a recorded exit goes
    straight to verification; a dead session gets the resume message
    when its stage landed, else a fresh spawn with the LANDED_STATE
    summary; a live identity refuses (v1's recorded leniency)."""
    row = latest_stage_run(seams.ledger, run.run_id, stage)
    worktree = _worktree_of(run)
    if row is not None and row.ended_at is not None:
        # (a) the exit was recorded; the verification is the missing step
        facts = StageFacts(worktree=worktree, branch=run.branch, final_text=None)
        verification = verify_stage(
            seams.runner, stage=stage, facts=facts, store=seams.store, clock=seams.clock
        )
        if verification.ok:
            apply_transition(
                seams.ledger,
                store=seams.store,
                clock=seams.clock,
                run_id=run.run_id,
                event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=stage),
            )
        else:
            _fail(
                seams,
                run.run_id,
                "verify:" + "+".join(sorted(f.kind.value for f in verification.findings)),
            )
        return
    if row is not None and row.pid is not None:
        identity = identity_for(row.pid, seams.proc_root)
        live = (
            identity is not None
            and row.boot_id is not None
            and row.startticks is not None
            and identity.boot_id == row.boot_id
            and identity.startticks == row.startticks
        )
        if live:
            raise SessionLive(row.pid)
    landed = _stage_landed(seams, run, stage)
    digest = _landed_text(seams, run)
    prompt: Prompt = build_prompt(
        parsed, chunk=chunk_number, stage=stage, landed=digest if landed else None
    )
    attempt = (row.attempt + 1) if row is not None else 1
    exit_ = _run_agent(
        seams,
        run,
        stage=stage,
        attempt=attempt,
        kind={1: "planner", 2: "implementer", 3: "reviewer"}[stage],
        prompt=prompt.text,
        session_id=row.session_id if row is not None else None,
        resume_session=landed and row is not None and row.session_id is not None,
    )
    facts = StageFacts(worktree=worktree, branch=run.branch, final_text=exit_.final_text)
    verification = verify_stage(
        seams.runner,
        stage=stage,
        facts=facts,
        store=seams.store,
        clock=seams.clock,
    )
    if not verification.ok:
        _fail(
            seams,
            run.run_id,
            "verify:" + "+".join(sorted(f.kind.value for f in verification.findings)),
        )
        return
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=stage),
    )
    if stage == 2 and verification.report is not None:
        # The resumed stage 2 spills the evidence too: stage 3's §3
        # handoff must not depend on whether the stage ran in this
        # process or was reconciled after a crash.
        _persist_stage2_evidence(seams, run.run_id, attempt, verification.report)


def _stage_landed(seams: Seams, run: Run, stage: int) -> bool:
    """The stage's landed facts (§6b): stage 1 — an added plan file;
    stages 2/3 — at least one commit and a clean tree."""
    runner = seams.runner
    worktree = _worktree_of(run)
    if stage == 1:
        added = runner.run(
            [
                "git",
                "-C",
                str(worktree),
                "diff",
                "--name-only",
                "--diff-filter=A",
                "origin/main..HEAD",
            ]
        )
        return any(
            path.startswith(".artifacts/plans/")
            for path in added.stdout.decode(errors="replace").splitlines()
        )
    commits = runner.run(["git", "-C", str(worktree), "log", "--format=%H", "origin/main..HEAD"])
    status = runner.run(["git", "-C", str(worktree), "status", "--porcelain"])
    clean = status.returncode == 0 and status.stdout.strip() == b""
    return bool(commits.stdout.strip()) and clean


def finish_run(seams: Seams, run_id: str) -> DispatchOutcome:
    """``dispatch finish`` (plan §11.7): from a parked READY_FOR_MERGE
    or a MERGED row — watch-merge confirms, closures, teardown. A DONE
    row replays nothing (the archive; zero writes)."""
    run = _require_row(seams, run_id)
    if run.state is RunState.DONE:
        return _outcome_of(run)
    if run.state is RunState.FINISHING:
        _reconcile_finishing(seams, run)
        fresh = _require_row(seams, run_id)
        if fresh.state is RunState.DONE:
            return _outcome_of(fresh)
        _teardown_run(seams, fresh)
        return _outcome_of(_require_row(seams, run_id))
    if run.state not in (RunState.READY_FOR_MERGE, RunState.MERGED):
        raise RunNotResumable(f"finish from {run.state.value}")
    _plan_of_run(seams, run)  # the plan must still parse for a finish
    return _finish_guarded(seams, run)


def abort_run(seams: Seams, run_id: str) -> AbortOutcome:
    """``dispatch abort`` (design §13): stop only the children the
    harness itself started, by their recorded pid, the identity triple
    re-checked before each signal; remove nothing. The transition is
    written first (plan §8 / D4) — a terminal run refuses through the
    table's deny before anything is signalled."""
    _require_row(seams, run_id)
    apply_transition(
        seams.ledger,
        store=seams.store,
        clock=seams.clock,
        run_id=run_id,
        event=DispatchEvent(DispatchEventKind.ABORT),
    )
    candidates: list[tuple[int, str, int]] = []
    signalled: list[int] = []
    for pid, boot_id, startticks in unended_signal_triples(seams.ledger, run_id):
        identity = identity_for(pid, seams.proc_root)
        if identity is None or identity.boot_id != boot_id or identity.startticks != startticks:
            continue  # a recycled pid is never signalled
        candidates.append((pid, boot_id, startticks))
        signalled.append(pid)
        # The child may already be gone; nothing to escalate then.
        with contextlib.suppress(ProcessLookupError):
            seams.signal_pid(pid, signal.SIGTERM)
    seams.sleeper.sleep(ABORT_GRACE_SECONDS)
    for pid, boot_id, startticks in candidates:
        identity = identity_for(pid, seams.proc_root)
        if identity is None or identity.boot_id != boot_id or identity.startticks != startticks:
            continue  # died inside the grace window, or the identity was recycled
        with contextlib.suppress(ProcessLookupError):
            seams.signal_pid(pid, signal.SIGKILL)
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.abort", "signalled": signalled},
        run_id=run_id,
    )
    return AbortOutcome(run_id=run_id, state=RunState.ABORTED, signalled=tuple(signalled))


def dispatch_status(conn: sqlite3.Connection) -> tuple[Run, ...]:
    """The ``dispatch status`` rows: every run, newest first (the CLI
    renders; the library reads)."""
    rows = conn.execute("SELECT run_id FROM run ORDER BY created_at DESC, rowid DESC").fetchall()
    runs = [get_run(conn, str(row[0])) for row in rows]
    return tuple(run for run in runs if run is not None)
