"""The walk's queue step (stage-1 chunk-4 plan D1, D5-D13, D16, D19, §5):
idempotent enqueue, shadow and enforce decisions, landing turn routing,
proxy landing, post-merge completion, and ejection classification.

Every decision is a pure function over supplied values; every effect
composes chunk 1-3's queue package and never re-implements a guard or a
transition (design §3).
"""

from __future__ import annotations

from datetime import datetime
from typing import TYPE_CHECKING

from harness.dispatch.ledger import Run
from harness.gh.client import Transport
from harness.gh.runs import CiRun, ci_pull_runs
from harness.queue.errors import NoEvidenceRun
from harness.queue.facts import evidence_run_of
from harness.queue.rows import EntryState, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, get_entry

if TYPE_CHECKING:
    from harness.dispatch.orchestrator import Seams as OrchestratorSeams


def queue_seams_of(seams: OrchestratorSeams) -> QueueSeams:
    """Project the orchestrator's :class:`Seams` onto :class:`QueueSeams`
    without constructing any dependency inside the queue package."""
    return QueueSeams(
        main_checkout=seams.main_checkout,
        runner=seams.runner,
        client=seams.client,
        ledger=seams.ledger,
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
        home=seams.home,
        scratch_dir=seams.scratch_dir,
        watch_script=seams.script,
        proc_root=seams.proc_root,
        target_env=seams.target_env,
    )


def _evidence_started_at(run: CiRun) -> datetime:
    """The evidence run's aware ``createdAt`` instant (D2); a missing or
    naive cell raises :class:`Transport`."""
    if run.created_at is None:
        raise Transport("evidence run carried no createdAt")
    try:
        instant = datetime.fromisoformat(run.created_at)
    except ValueError as error:
        raise Transport(f"evidence run createdAt was not ISO: {error}") from error
    if instant.tzinfo is None:
        raise Transport("evidence run createdAt was naive")
    return instant


def _resolve_evidence(
    seams: OrchestratorSeams, run: Run, *, strict: bool
) -> tuple[CiRun, datetime] | None:
    """Read the PR's evidence run for ``run.branch`` (D2).

    When ``strict`` is true (``enforce`` mode), an absent evidence run
    raises :class:`NoEvidenceRun` (exit 3, nothing written). When false
    (``shadow`` mode), an absent evidence run returns ``None`` so the
    caller logs a NOTE and lets the walk merge as today (D7, D19).
    """
    if run.branch is None:
        if strict:
            raise NoEvidenceRun(run.pr or 0, run.verified_sha or "")
        return None
    head = run.verified_sha or ""
    runs = ci_pull_runs(seams.client, run.branch)
    evidence = evidence_run_of(runs, head)
    if evidence is None:
        if strict:
            raise NoEvidenceRun(run.pr or 0, head)
        return None
    return evidence, _evidence_started_at(evidence)


def ensure_entry(seams: OrchestratorSeams, run: Run, *, strict: bool = True) -> QueueEntry | None:
    """Idempotent enqueue for a walk at ``MERGING`` (stage-1 chunk-4
    plan D5, D13).

    Returns the stored :class:`QueueEntry`, or ``None`` when the PR
    carries ``ci-fix`` (D13: ``ci-fix`` PRs bypass the queue) or, when
    ``strict=False`` (shadow mode), when no qualifying evidence run
    exists yet.

    - An existing ``waiting``, ``batched``, or ``landed`` row returns as
      is without any ``gh`` read.
    - An existing ``ejected`` or ``dropped`` row on the same head returns
      as is (nothing written).
    - For a new row, checks ``ci-fix`` labels once at enqueue time before
      reading the evidence run; a ``ci-fix`` PR is never enqueued.
    - Otherwise reads the evidence run (D2; raises
      :class:`NoEvidenceRun` when ``strict=True`` and absent) and calls
      chunk 1's :func:`enqueue`.
    """
    if run.pr is None:
        raise ValueError("walk at MERGING carries no PR number")
    existing = get_entry(seams.ledger, run.pr)
    if existing is not None and existing.state in (
        EntryState.WAITING,
        EntryState.BATCHED,
        EntryState.LANDED,
    ):
        return existing
    if (
        existing is not None
        and existing.state in (EntryState.EJECTED, EntryState.DROPPED)
        and existing.head_sha == (run.verified_sha or "")
    ):
        return existing
    if existing is None:
        from harness.pr.merge import CI_FIX_LABEL, _draft_and_labels_of

        _, labels = _draft_and_labels_of(seams.client, run.pr)
        if CI_FIX_LABEL in labels:
            return None
    resolved = _resolve_evidence(seams, run, strict=strict)
    if resolved is None:
        return None
    evidence, started_at = resolved
    if run.branch is None or run.verified_sha is None:
        raise ValueError("walk at MERGING carries no branch or verified_sha")
    entry, _verdict = enqueue(
        seams.ledger,
        pr=run.pr,
        branch=run.branch,
        head_sha=run.verified_sha,
        evidence_run_id=evidence.database_id,
        evidence_started_at=started_at,
        run_id=run.run_id,
        singleton=False,
        clock=seams.clock,
    )
    return entry
