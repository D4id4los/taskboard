"""The dossier and the propose loop (design §12, stage-1 plan D10).

``build_dossier`` reads the local cache only (P6: the store is the
cache; the operator syncs first — the verb's contract is local
judgement support, so there is no network path here). ``plan_propose``
renders the ``propose.md`` template over the dossier, runs
:func:`harness.llm.structured.ask_typed` with the proposal's own
constructor and validator over the dossier's issue facts, logs the
outcome (a ``note`` before the files are written, a ``refusal`` when
the model cannot produce a valid proposal), and writes the ``.json``
envelope and the ``.md`` table with numbered ruling questions. The
proposal never writes a dispatch plan: an ``--out`` basename ending in
``-dispatch-plan`` is Usage-refused before anything runs, and the
function takes no ``GhClient`` at all — its signature cannot call a
write verb.
"""

import dataclasses
import json
import sqlite3
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from datetime import date, datetime
from pathlib import Path

from harness.clock import Clock
from harness.errors import Usage
from harness.issues import due as issues_due
from harness.issues import rank as issues_rank
from harness.issues import store as issues_store
from harness.llm.client import ChatClient
from harness.llm.structured import DEFAULT_ATTEMPTS, Rejected, ask_typed
from harness.logstore import EventKind, EventStore, append, make_event
from harness.planning.proposal import (
    COMMIT_KINDS,
    EFFORT_KINDS,
    MAX_CHUNK_ISSUES,
    MAX_DOSSIER_BODY_CHARS,
    MAX_DOSSIER_ISSUES,
    MAX_PROPOSED_CHUNKS,
    PROPOSAL_SCHEMA,
    ChunkProposal,
    IssueFacts,
    from_mapping,
    validate_proposal,
)
from harness.prompts import templates

#: The refusal detail's reason kind for an exhausted loop.
_REJECTED_REASON = "proposal_rejected"


class DispatchPlanOutRefused(Usage):
    """The proposal's ``--out`` basename ends in ``-dispatch-plan`` (exit
    4): a proposal is an input to acceptance, never a dispatch plan
    (AGENTS §7, D10). ``detail()`` carries the refused path."""

    def __init__(self, message: str, *, out: str) -> None:
        super().__init__(message)
        self.out = out

    def detail(self) -> dict[str, object]:
        return {"out": self.out}


@dataclass(frozen=True)
class DossierEntry:
    """One dossier row: the ranked facts plus the body excerpt (D10)."""

    number: int
    title: str
    labels: tuple[str, ...]
    tier: str
    due: bool
    next_look_at: str | None
    body_excerpt: str
    body_truncated: bool


@dataclass(frozen=True)
class Dossier:
    """The dossier: ranked entries, actionable first, then the due looks."""

    entries: tuple[DossierEntry, ...]


@dataclass(frozen=True)
class ProposeResult:
    """The accepted proposal and the two files it was written to."""

    proposal: ChunkProposal
    written_json: Path
    written_md: Path


def _excerpt(body: str, limit: int) -> tuple[str, bool]:
    truncated = len(body) > limit
    return (body[:limit], truncated)


def build_dossier(
    conn: sqlite3.Connection,
    *,
    now: datetime,
    milestone_order: Sequence[str],
    limit: int = MAX_DOSSIER_ISSUES,
) -> Dossier:
    """Rank every open cached row (actionable first, then the remaining
    tiers — the ranking's own order), append ``due_rows`` entries the
    rank list does not already carry (dedupe by number; with the
    current store semantics the due listing is a subset of the open
    rows, so the pass is a dedupe by construction), then truncate to
    ``limit``. Pure over the store connection and the injected ``now``
    — no ``gh`` call."""
    facts: dict[int, tuple[issues_store.StoredIssue, str | None]] = {}
    rows: list[issues_rank.RankRow] = []
    for stored, next_look_at in issues_store.open_issues_with_look(conn):
        facts[stored.number] = (stored, next_look_at)
        rows.append(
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
        )
    ranked = issues_rank.rank(rows, now=now, milestone_order=milestone_order)
    by_number = {entry.number: entry for entry in ranked}
    entries = [_dossier_entry(entry.number, facts, by_number, now=now) for entry in ranked]
    for due_entry in issues_due.due_rows(conn, now=now):
        if due_entry.number in facts and all(entry.number != due_entry.number for entry in entries):
            entries.append(_dossier_entry(due_entry.number, facts, by_number, now=now))
    return Dossier(entries=tuple(entries[:limit]))


def _dossier_entry(
    number: int,
    facts: Mapping[int, tuple[issues_store.StoredIssue, str | None]],
    by_number: Mapping[int, issues_rank.RankEntry],
    *,
    now: datetime,
) -> DossierEntry:
    stored, next_look_at = facts[number]
    ranked = by_number.get(number)
    excerpt, truncated = _excerpt(stored.body or "", MAX_DOSSIER_BODY_CHARS)
    return DossierEntry(
        number=number,
        title=stored.title,
        labels=stored.labels,
        tier=ranked.tier if ranked is not None else issues_rank.TIER_NEEDS_TRIAGE,
        due=ranked.due
        if ranked is not None
        else issues_due.is_due(stored.state, stored.labels, next_look_at, now=now),
        next_look_at=next_look_at,
        body_excerpt=excerpt,
        body_truncated=truncated,
    )


def render_dossier_markdown(dossier: Dossier) -> str:
    """The prompt's dossier section: one markdown table row per entry
    (the excerpt's newlines collapse — a table cell is one line)."""
    lines = [
        "| number | tier | due | labels | next look | title | excerpt |",
        "| --- | --- | --- | --- | --- | --- | --- |",
    ]
    for entry in dossier.entries:
        excerpt = entry.body_excerpt.replace("\n", " ")
        if entry.body_truncated:
            excerpt += " …"
        lines.append(
            "| {number} | {tier} | {due} | {labels} | {look} | {title} | {excerpt} |".format(
                number=entry.number,
                tier=entry.tier,
                due="yes" if entry.due else "no",
                labels=", ".join(entry.labels) or "(none)",
                look=entry.next_look_at or "",
                title=entry.title.replace("|", "\\|"),
                excerpt=excerpt.replace("|", "\\|"),
            )
        )
    return "\n".join(lines)


def render_prompt(dossier: Dossier) -> str:
    """The ``propose.md`` template over the dossier (the shared prompt
    loader; a missing template fails loudly)."""
    template = templates.load("propose.md")
    return template.format(
        max_issues_per_chunk=MAX_CHUNK_ISSUES,
        max_chunks=MAX_PROPOSED_CHUNKS,
        proposal_schema=PROPOSAL_SCHEMA,
        dossier_markdown=render_dossier_markdown(dossier),
    )


def proposal_response_schema() -> dict[str, object]:
    """The ``json_schema`` rung's request schema — the shape
    :func:`from_mapping` constructs from, sent with every propose call."""
    return {
        "type": "object",
        "properties": {
            "schema": {"type": "string", "const": PROPOSAL_SCHEMA},
            "v": {"type": "integer", "const": 1},
            "chunks": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "title": {"type": "string"},
                        "kind": {"type": "string", "enum": list(COMMIT_KINDS)},
                        "issues": {"type": "array", "items": {"type": "integer"}},
                        "depends_on": {"type": "array", "items": {"type": "string"}},
                        "effort": {"type": "string", "enum": list(EFFORT_KINDS)},
                        "risks": {"type": "string"},
                        "acceptance": {"type": "array", "items": {"type": "string"}},
                        "ux_journey": {"type": ["string", "null"]},
                    },
                    "required": [
                        "id",
                        "title",
                        "kind",
                        "issues",
                        "depends_on",
                        "effort",
                        "risks",
                        "acceptance",
                        "ux_journey",
                    ],
                    "additionalProperties": False,
                },
            },
            "notes": {"type": "string"},
        },
        "required": ["schema", "v", "chunks", "notes"],
        "additionalProperties": False,
    }


def _refuse_dispatch_plan_out(out_json: Path, out_md: Path) -> None:
    """The acceptance clause as a guard: a proposal never becomes a
    dispatch plan, so a ``-dispatch-plan`` basename is Usage-refused
    before anything runs."""
    for path in (out_json, out_md):
        stem = path.name
        for suffix in (".json", ".md"):
            if stem.endswith(suffix):
                stem = stem[: -len(suffix)]
        if stem.endswith("-dispatch-plan"):
            raise DispatchPlanOutRefused(
                "the proposal's --out basename may not end in -dispatch-plan", out=str(path)
            )


def _log(
    store_home: Path,
    kind: EventKind,
    data: Mapping[str, object],
    *,
    clock: Clock,
    run_id: str | None,
) -> None:
    append(
        EventStore(home=store_home),
        make_event(kind, "harness", dict(data), clock=clock, run_id=run_id),
    )


def plan_propose(
    client: ChatClient,
    conn: sqlite3.Connection,
    *,
    now: datetime,
    milestone_order: Sequence[str],
    model: str,
    out_json: Path,
    out_md: Path,
    store_home: Path,
    clock: Clock,
    run_id: str | None = None,
    attempts: int = DEFAULT_ATTEMPTS,
    limit: int = MAX_DOSSIER_ISSUES,
) -> ProposeResult | Rejected:
    """Dossier → template → ``ask_typed`` → the two files. On
    :class:`Rejected` the give-up is logged as a ``refusal`` event and
    the result returned (the verb maps it to exit 5); on success a
    ``note`` event precedes the writes (P5's log-before-act)."""
    _refuse_dispatch_plan_out(out_json, out_md)
    dossier = build_dossier(conn, now=now, milestone_order=milestone_order, limit=limit)
    known = {
        entry.number: IssueFacts(number=entry.number, labels=entry.labels)
        for entry in dossier.entries
    }
    outcome = ask_typed(
        client,
        render_prompt(dossier),
        model=model,
        construct=from_mapping,
        validator=lambda proposal: validate_proposal(proposal, known=known),
        attempts=attempts,
        response_schema=proposal_response_schema(),
    )
    if isinstance(outcome, Rejected):
        _log(
            store_home,
            EventKind.REFUSAL,
            {
                "verb": "plan_propose",
                "reason": _REJECTED_REASON,
                "attempts": [
                    {
                        "attempt": record.attempt,
                        "violations": list(record.violations),
                        "construction_failed": record.construction_failed,
                    }
                    for record in outcome.attempts
                ],
            },
            clock=clock,
            run_id=run_id,
        )
        return outcome
    proposal = outcome
    _log(
        store_home,
        EventKind.NOTE,
        {
            "verb": "plan_propose",
            "out_json": str(out_json),
            "out_md": str(out_md),
            "chunk_count": len(proposal.chunks),
        },
        clock=clock,
        run_id=run_id,
    )
    out_json.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(_json_document(proposal, dossier, model=model), encoding="utf-8")
    out_md.write_text(
        render_proposal_markdown(proposal, dossier, date=clock.now().date()), encoding="utf-8"
    )
    return ProposeResult(proposal=proposal, written_json=out_json, written_md=out_md)


def _json_document(proposal: ChunkProposal, dossier: Dossier, *, model: str) -> str:
    """The ``.json`` file: the ``harness/plan/propose`` envelope, the
    proposal document, and the dossier summary it was built from (D10)."""
    document: dict[str, object] = {
        "schema": "harness/plan/propose",
        "v": 1,
        "model": model,
        "proposal": {
            "schema": PROPOSAL_SCHEMA,
            "v": 1,
            "chunks": [dataclasses.asdict(chunk) for chunk in proposal.chunks],
            "notes": proposal.notes,
        },
        "dossier_summary": {
            "issue_count": len(dossier.entries),
            "due_count": sum(1 for entry in dossier.entries if entry.due),
            "tiers": {
                tier: sum(1 for entry in dossier.entries if entry.tier == tier)
                for tier in sorted({entry.tier for entry in dossier.entries})
            },
        },
    }
    return json.dumps(document, indent=2) + "\n"


def render_proposal_markdown(proposal: ChunkProposal, dossier: Dossier, *, date: date) -> str:
    """The ``.md`` file: the chunk table and the numbered ruling
    questions (D10/D17) — input to the operator's acceptance, rendered
    purely from the proposal's own fields. Golden-pinned."""
    lines = [
        f"# Chunking proposal — {date.isoformat()}",
        "",
        f"Built from the ranked dossier ({len(dossier.entries)} issues). This proposal is",
        "input to the operator's acceptance — it is not a dispatch plan and",
        "dispatches nothing (AGENTS §7).",
        "",
        "| id | kind | effort | issues | depends on | title |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for chunk in proposal.chunks:
        lines.append(
            "| {id} | {kind} | {effort} | {issues} | {deps} | {title} |".format(
                id=chunk.id,
                kind=chunk.kind,
                effort=chunk.effort,
                issues=", ".join(str(number) for number in chunk.issues) or "(none)",
                deps=", ".join(chunk.depends_on) or "(none)",
                title=chunk.title.replace("|", "\\|"),
            )
        )
    lines.extend(("", "## Numbered ruling questions", ""))
    for index, chunk in enumerate(proposal.chunks, start=1):
        lines.append(
            f"{index}. `{chunk.id}` — {chunk.title}: accept the boundary over issues "
            f"{', '.join(str(number) for number in chunk.issues) or '(none)'}? "
            f"Risks recorded: {chunk.risks}"
        )
    lines.extend(("", "## Acceptance per chunk", ""))
    for chunk in proposal.chunks:
        lines.append(f"### {chunk.id} — {chunk.title}")
        lines.append("")
        lines.extend(f"- {item}" for item in chunk.acceptance)
        if chunk.ux_journey is not None:
            lines.append(f"- UX journey plan: {chunk.ux_journey}")
        lines.append("")
    if proposal.notes:
        lines.extend(("## Notes", "", proposal.notes, ""))
    return "\n".join(lines).rstrip() + "\n"
