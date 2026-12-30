"""The dossier and the propose loop (stage-1 plan D10/B5) over the fake
client and a throwaway store.

The dossier reads the local cache only; the client is always
:class:`fixtures.chat_client.FakeChatClient`; the ``.md`` renderer is
golden-pinned from frozen fixture rows; the proposal never writes a
dispatch plan and its signature cannot call a write verb (no
``GhClient`` parameter exists).
"""

import json
import sqlite3
from datetime import UTC, date, datetime, timedelta
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.chat_client import FakeChatClient

from harness.clock import FrozenClock
from harness.errors import Refused, Usage
from harness.gh.issues import Issue
from harness.issues.due import snooze
from harness.issues.store import upsert_issues
from harness.llm.client import Completion, TokenUsage
from harness.llm.providers import ProviderConfig, make_client
from harness.llm.structured import Rejected
from harness.logstore import EventKind, EventStore, show_events
from harness.planning.proposal import (
    MAX_DOSSIER_BODY_CHARS,
    PROPOSAL_SCHEMA,
    IssueFacts,
    validate_proposal,
)
from harness.planning.propose import (
    ProposeResult,
    build_dossier,
    plan_propose,
    render_proposal_markdown,
)

NOW = datetime(2026, 6, 1, 12, 0, 0, tzinfo=UTC)
_FROZEN = FrozenClock(NOW)
_REPORT_DATE = date(2026, 6, 1)
_INSTANT = NOW.isoformat()
_BACKLOG = ("backlog", "bug", "p2", "effort:low", "scope:existing")
_MODEL = "qwen/qwen3-coder-30b"
_ORDER = ("pipeline-harness",)

_GOLDENS = Path(__file__).resolve().parent / "goldens"

#: The document the fake client replays: a valid two-chunk proposal.
_GOOD_PROPOSAL: dict[str, object] = {
    "schema": PROPOSAL_SCHEMA,
    "v": 1,
    "notes": "two coherent slices",
    "chunks": [
        {
            "id": "lint-the-verbs",
            "title": "the commit lint",
            "kind": "fix",
            "issues": [101],
            "depends_on": [],
            "effort": "low",
            "risks": "touches every commit",
            "acceptance": ["the lint passes on the tree"],
            "ux_journey": None,
        },
        {
            "id": "watch-the-prs",
            "title": "the pr watch",
            "kind": "feat",
            "issues": [102],
            "depends_on": ["lint-the-verbs"],
            "effort": "medium",
            "risks": "none recorded",
            "acceptance": ["the watch exits green"],
            "ux_journey": ".artifacts/plans/journey.md",
        },
    ],
}


def _seed(
    conn: sqlite3.Connection,
    number: int,
    *,
    body: str = "a body",
    labels: tuple[str, ...] = _BACKLOG,
) -> None:
    upsert_issues(
        conn,
        (
            Issue(
                number=number,
                title=f"issue {number}",
                state="OPEN",
                created_at="2026-01-01T00:00:00Z",
                updated_at="2026-01-02T00:00:00Z",
                labels=labels,
                body=body,
            ),
        ),
        fetched_at=_INSTANT,
    )


def _client_replaying(*payloads: str) -> FakeChatClient:
    return FakeChatClient(
        scripted=[
            Completion(text=payload, usage=TokenUsage(10, 20, 30), finish_reason="stop")
            for payload in payloads
        ]
    )


def _propose(
    tmp_store: sqlite3.Connection,
    tmp_path: Path,
    client: FakeChatClient,
) -> ProposeResult | Rejected:
    return plan_propose(
        client,
        tmp_store,
        now=NOW,
        milestone_order=_ORDER,
        model=_MODEL,
        out_json=tmp_path / "out" / "proposal.json",
        out_md=tmp_path / "out" / "proposal.md",
        store_home=tmp_path / "home",
        clock=_FROZEN,
    )


# --- the dossier (D10) ---


def test_builds_dossier_from_rank_and_due(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 1)
    _seed(tmp_store, 2)
    dossier = build_dossier(tmp_store, now=NOW, milestone_order=_ORDER)
    assert tuple(entry.number for entry in dossier.entries) == (1, 2)
    # The due pass never duplicates a number (dedupe by construction:
    # the due listing is a subset of the open rows).
    assert len({entry.number for entry in dossier.entries}) == len(dossier.entries)
    assert dossier.entries[0].tier == "actionable"
    assert all(entry.body_excerpt == "a body" for entry in dossier.entries)
    assert all(entry.body_truncated is False for entry in dossier.entries)


def test_dossier_carries_the_due_flag_and_look(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 1)
    _seed(tmp_store, 2)
    yesterday = (NOW - timedelta(days=1)).isoformat()
    snooze(tmp_store, 2, until=yesterday, reason=None, clock=_FROZEN)
    dossier = build_dossier(tmp_store, now=NOW, milestone_order=_ORDER)
    due_entries = {entry.number: entry for entry in dossier.entries if entry.due}
    assert set(due_entries) == {2}
    assert due_entries[2].next_look_at == yesterday


def test_dossier_body_truncated_at_bound(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 1, body="x" * (MAX_DOSSIER_BODY_CHARS + 10))
    dossier = build_dossier(tmp_store, now=NOW, milestone_order=_ORDER)
    entry = dossier.entries[0]
    assert entry.body_truncated is True
    assert len(entry.body_excerpt) == MAX_DOSSIER_BODY_CHARS


def test_dossier_limit_truncates(tmp_store: sqlite3.Connection) -> None:
    for number in range(1, 5):
        _seed(tmp_store, number)
    dossier = build_dossier(tmp_store, now=NOW, milestone_order=_ORDER, limit=2)
    assert tuple(entry.number for entry in dossier.entries) == (1, 2)


# --- the propose loop (D10) ---


def test_propose_writes_json_and_md(tmp_store: sqlite3.Connection, tmp_path: Path) -> None:
    _seed(tmp_store, 101)
    _seed(tmp_store, 102)
    result = _propose(tmp_store, tmp_path, _client_replaying(json.dumps(_GOOD_PROPOSAL)))
    assert not isinstance(result, Rejected)
    assert result.written_json == tmp_path / "out" / "proposal.json"
    document = json.loads(result.written_json.read_text(encoding="utf-8"))
    assert document["schema"] == "harness/plan/propose"
    assert document["v"] == 1
    assert document["proposal"]["chunks"][0]["id"] == "lint-the-verbs"
    assert document["dossier_summary"]["issue_count"] == 2
    markdown = result.written_md.read_text(encoding="utf-8")
    assert markdown == render_proposal_markdown(
        result.proposal,
        build_dossier(tmp_store, now=NOW, milestone_order=_ORDER),
        date=_REPORT_DATE,
    )


def test_propose_md_carries_numbered_ruling_questions(
    tmp_store: sqlite3.Connection, tmp_path: Path
) -> None:
    _seed(tmp_store, 101)
    _seed(tmp_store, 102)
    result = _propose(tmp_store, tmp_path, _client_replaying(json.dumps(_GOOD_PROPOSAL)))
    assert not isinstance(result, Rejected)
    markdown = result.written_md.read_text(encoding="utf-8")
    numbered = [line for line in markdown.splitlines() if line.startswith(("1. `", "2. `"))]
    assert len(numbered) == 2
    assert result.proposal.chunks[0].id in numbered[0]
    assert result.proposal.chunks[1].id in numbered[1]


def test_propose_calls_no_write_verb(tmp_store: sqlite3.Connection, tmp_path: Path) -> None:
    # The signature carries no GhClient and no runner: the only calls the
    # loop can make are the fake client's complete() calls, and the only
    # writes are the two --out files. The dossier's source is the local
    # store, so no subprocess or gh call exists on this path at all.
    _seed(tmp_store, 101)
    _seed(tmp_store, 102)
    client = _client_replaying(json.dumps(_GOOD_PROPOSAL))
    result = _propose(tmp_store, tmp_path, client)
    assert not isinstance(result, Rejected)
    assert len(client.calls) == 1
    written = sorted(path.name for path in (tmp_path / "out").iterdir())
    assert written == ["proposal.json", "proposal.md"]


def test_propose_refuses_dispatch_plan_out_name(
    tmp_store: sqlite3.Connection, tmp_path: Path
) -> None:
    client = _client_replaying(json.dumps(_GOOD_PROPOSAL))
    for name in ("2026-06-01-thing-dispatch-plan.json", "2026-06-01-thing-dispatch-plan.md"):
        with pytest.raises(Usage):
            plan_propose(
                client,
                tmp_store,
                now=NOW,
                milestone_order=_ORDER,
                model=_MODEL,
                out_json=tmp_path / name,
                out_md=tmp_path / "proposal.md",
                store_home=tmp_path / "home",
                clock=_FROZEN,
            )
    assert client.calls == []


def test_propose_rejected_leaves_no_files(tmp_store: sqlite3.Connection, tmp_path: Path) -> None:
    _seed(tmp_store, 101)
    client = _client_replaying("not json at all", "still nothing")
    result = _propose(tmp_store, tmp_path, client)
    assert isinstance(result, Rejected)
    assert len(result.attempts) == 2
    assert not (tmp_path / "out" / "proposal.json").exists()


def test_propose_no_provider_refused(tmp_path: Path) -> None:
    # The no-provider refusal sits at the client factory (the verb maps
    # Refused to exit 3); this is the factory-level pin.
    with pytest.raises(Refused):
        make_client(
            ProviderConfig(),
            clock=_FROZEN,
            sleeper=RecordingSleeper(),
            store=EventStore(home=tmp_path / "home"),
        )


def test_propose_log_event(tmp_store: sqlite3.Connection, tmp_path: Path) -> None:
    _seed(tmp_store, 101)
    _seed(tmp_store, 102)
    home = tmp_path / "home"
    client = _client_replaying(json.dumps(_GOOD_PROPOSAL))
    result = plan_propose(
        client,
        tmp_store,
        now=NOW,
        milestone_order=_ORDER,
        model=_MODEL,
        out_json=tmp_path / "out" / "proposal.json",
        out_md=tmp_path / "out" / "proposal.md",
        store_home=home,
        clock=_FROZEN,
    )
    assert not isinstance(result, Rejected)
    events = show_events(home)
    assert [event.kind for event in events] == [EventKind.NOTE]
    assert events[0].data["verb"] == "plan_propose"
    assert events[0].data["chunk_count"] == 2

    # The rejected path logs a refusal instead.
    home2 = tmp_path / "home2"
    rejected_client = _client_replaying("no json", "still no json")
    rejected = plan_propose(
        rejected_client,
        tmp_store,
        now=NOW,
        milestone_order=_ORDER,
        model=_MODEL,
        out_json=tmp_path / "out2" / "proposal.json",
        out_md=tmp_path / "out2" / "proposal.md",
        store_home=home2,
        clock=_FROZEN,
    )
    assert isinstance(rejected, Rejected)
    events2 = show_events(home2)
    assert [event.kind for event in events2] == [EventKind.REFUSAL]
    assert events2[0].data["reason"] == "proposal_rejected"


def test_proposal_markdown_golden(tmp_store: sqlite3.Connection, tmp_path: Path) -> None:
    _seed(tmp_store, 101)
    _seed(tmp_store, 102)
    client = _client_replaying(json.dumps(_GOOD_PROPOSAL))
    result = plan_propose(
        client,
        tmp_store,
        now=NOW,
        milestone_order=_ORDER,
        model=_MODEL,
        out_json=tmp_path / "proposal.json",
        out_md=tmp_path / "proposal.md",
        store_home=tmp_path / "home",
        clock=_FROZEN,
    )
    assert not isinstance(result, Rejected)
    dossier = build_dossier(tmp_store, now=NOW, milestone_order=_ORDER)
    markdown = render_proposal_markdown(result.proposal, dossier, date=_REPORT_DATE)
    golden = _GOLDENS / "plan_propose_report.md"
    assert markdown == golden.read_text(encoding="utf-8")
    # The loop's own validator accepted it; the proposal re-validates
    # over the dossier facts here (the non-vacuity witness end to end).
    known = {
        101: IssueFacts(number=101, labels=_BACKLOG),
        102: IssueFacts(number=102, labels=_BACKLOG),
    }
    assert validate_proposal(result.proposal, known=known) == ()
