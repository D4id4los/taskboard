"""The out-of-scope filing step (design §12/§14, ruling Q5; stage-1
chunk-11 plan D7).

A verified stage report's ``out_of_scope`` entries reach the tracker
through the GitHub layer — this module composes it (the corpus carrier,
``rank_candidates``, ``issue_create``, ``issue_comment``) and
re-implements none of it. Search-first is both AGENTS §7's law and what
makes a replay idempotent: the corpus hit files a comment whose marker
scan absorbs a second pass; the no-hit path creates with
``confirm_not_duplicate=True`` — the step already searched.

The label set is the constant ``FILED_OUT_OF_SCOPE_LABELS`` (drift-pinned
against the schema table); the body carries the finding's body plus the
run's provenance line. Every item is best-effort: a failure is one NOTE
run event with the typed error class name, never an exception — the
stage is already verified (the prewarm-failure posture,
orchestrator.py's NOTE idiom). An empty list makes zero calls.
"""

import sqlite3
from dataclasses import dataclass

from harness.clock import Clock
from harness.config import FILED_OUT_OF_SCOPE_LABELS
from harness.dispatch.ledger import log_run_event
from harness.dispatch.report_block import OutOfScopeItem, StageReport
from harness.errors import HarnessError
from harness.gh.client import GhClient, required_int, required_str, rows_of
from harness.gh.issues import (
    CommentRef,
    IssueRef,
    issue_comment,
    issue_corpus_argv,
    issue_create,
    rank_candidates,
)
from harness.logstore import EventKind, EventStore


@dataclass(frozen=True)
class FiledNew:
    """One finding filed as a new issue."""

    item: OutOfScopeItem
    issue: IssueRef


@dataclass(frozen=True)
class FiledComment:
    """One finding filed as a comment on the search hit."""

    item: OutOfScopeItem
    issue: int
    comment: CommentRef


FilingOutcome = FiledNew | FiledComment


def _origin_line(run_id: str, chunk: int, stage: int, pr: int | None) -> str:
    if pr is None:
        return (
            f"Filed by the taskboard pipeline harness from run {run_id}"
            f" (chunk {chunk}, stage {stage})."
        )
    return (
        f"Filed by the taskboard pipeline harness from run {run_id}"
        f" (chunk {chunk}, stage {stage}, PR {pr})."
    )


def _filing_body(item: OutOfScopeItem, origin: str) -> str:
    return f"{item.body}\n\n{origin}"


def file_out_of_scope(
    client: GhClient,
    *,
    report: StageReport,
    run_id: str,
    chunk: int,
    stage: int,
    pr: int | None,
    ledger: sqlite3.Connection,
    store: EventStore,
    clock: Clock,
) -> tuple[FilingOutcome, ...]:
    """File every ``out_of_scope`` entry of a VERIFIED stage report.

    (A malformed block never reaches here: ``ReportMalformed`` fails the
    stage in the verifier before any filing seam. Signature note: the
    plan's sketch carried only the client; the event seams are part of
    the contract — D7.5's receipts and D7.6's failure NOTEs are run
    events, and the NOTE idiom needs the ledger/store/clock.)

    Per item: search the open-issue corpus first, comment on the best
    hit or create with the full constant label set; one NOTE receipt per
    item; failures are NOTEs (``outcome: "failed"``), never raised.
    """
    outcomes: list[FilingOutcome] = []
    origin = _origin_line(run_id, chunk, stage, pr)
    for item in report.out_of_scope:
        try:
            outcome = _file_one(client, item, origin)
        except HarnessError as error:
            _note(
                ledger,
                store,
                clock,
                run_id=run_id,
                data={
                    "verb": "dispatch.filing",
                    "outcome": "failed",
                    "error": type(error).__name__,
                    "title": item.title,
                },
            )
            continue
        outcomes.append(outcome)
        if isinstance(outcome, FiledNew):
            receipt = {"outcome": "created", "issue": outcome.issue.number}
        else:
            receipt = {"outcome": "commented", "issue": outcome.issue}
        _note(
            ledger,
            store,
            clock,
            run_id=run_id,
            data={
                "verb": "dispatch.filing",
                **receipt,
                "title": item.title,
            },
        )
    return tuple(outcomes)


def _file_one(client: GhClient, item: OutOfScopeItem, origin: str) -> FilingOutcome:
    """Search first, then comment on the hit or create. Any ``gh``
    failure propagates as the typed ``HarnessError`` the caller NOTES."""
    corpus_rows = rows_of(
        client.call_json(issue_corpus_argv(limit=client.policy.corpus_limit), write=False),
        "gh issue list stdout was not a JSON array of objects",
    )
    corpus = [(required_int(row, "number"), required_str(row, "title")) for row in corpus_rows]
    candidates = rank_candidates(item.title, corpus, threshold=client.policy.similarity_threshold)
    body = _filing_body(item, origin)
    if candidates:
        hit = candidates[0]
        comment = issue_comment(client, hit.number, body)
        return FiledComment(item=item, issue=hit.number, comment=comment)
    issue = issue_create(
        client,
        title=item.title,
        body=body,
        labels=FILED_OUT_OF_SCOPE_LABELS,
        # The step already searched above; the guard's refusal is
        # bypassed deliberately (D7.3).
        confirm_not_duplicate=True,
    )
    return FiledNew(item=item, issue=issue)


def _note(
    ledger: sqlite3.Connection,
    store: EventStore,
    clock: Clock,
    *,
    run_id: str,
    data: dict[str, object],
) -> None:
    log_run_event(ledger, store, clock, kind=EventKind.NOTE, data=data, run_id=run_id)


__all__ = [
    "FiledComment",
    "FiledNew",
    "FilingOutcome",
    "file_out_of_scope",
]
