"""Canned ``gh`` wire shapes and JSON builders (D2.8).

The builders reproduce the measured layouts of the stage-1 plan §1
(F1-F8) exactly — one place that would break loudly if gh's wire layout
ever changed and the client's parser with it:

- F3 transport failure: exit 1, stdout empty, stderr human text.
- F4 HTTP error via ``--include``: exit 1, stdout = status line +
  CRLF header block + blank line + JSON error body.
- F5 success via ``--include``: exit 0, stdout = status line + CRLF
  header block + blank line + JSON body. gh terminates every header
  line with ``\\r\\n`` and separates the body with ``\\r\\n\\r\\n``
  (measured 2026-12-30, ``wire/``; #2434) — the first cut of these
  builders carried bare ``\\n`` and hid that from the suite.
- F1/F6 JSON field sets per carrier.
"""

import json
from collections.abc import Mapping
from pathlib import Path
from typing import Any

from harness.runner import FakeResult

_WIRE_DIR = Path(__file__).parent / "wire"

#: The measured ``gh api --include repos/<slug>/rulesets`` stdout of
#: 2026-12-30 — response headers and a public JSON body only. Kept as a
#: file so the bytes are the wire's, not a re-typed shape (#2434).
LIVE_RULESETS_INCLUDE = (_WIRE_DIR / "gh-include-rulesets-2026-12-30.txt").read_bytes()


def live_rulesets_include() -> FakeResult:
    """F5 exactly as the wire carried it: the measured CRLF header
    block and the one-row ruleset list."""
    return FakeResult(returncode=0, stdout=LIVE_RULESETS_INCLUDE, stderr=b"")


def _include_stdout(status_line: str, headers: Mapping[str, str]) -> bytes:
    header_block = "".join(f"{name}: {value}\r\n" for name, value in headers.items())
    return f"{status_line}\r\n{header_block}\r\n".encode()


def api_ok(body: bytes, headers: Mapping[str, str] | None = None) -> FakeResult:
    """F5: a successful ``gh api --include`` response."""
    return FakeResult(
        returncode=0, stdout=_include_stdout("HTTP/2.0 200 OK", headers or {}) + body, stderr=b""
    )


def api_error(status: int, headers: Mapping[str, str] | None = None) -> FakeResult:
    """F4: a failed ``gh api --include`` response (exit 1)."""
    body = json.dumps({"message": f"HTTP {status}"}).encode()
    return FakeResult(
        returncode=1,
        stdout=_include_stdout(f"HTTP/2.0 {status} Error", headers or {}) + body,
        stderr=b"gh: HTTP error",
    )


def transport_failure() -> FakeResult:
    """F3: no structured artifact — stdout empty, stderr human text."""
    return FakeResult(returncode=1, stdout=b"", stderr=b"gh: dial tcp: connection refused")


def failures(count: int, factory: Any) -> list[Any]:
    """``count`` identical scripted failures before the success the
    caller appends."""
    return [factory() for _ in range(count)]


def issue_cli_json(
    *,
    number: int,
    title: str,
    state: str = "OPEN",
    created_at: str = "2026-01-01T00:00:00Z",
    updated_at: str = "2026-01-02T00:00:00Z",
    closed_at: str | None = None,
    labels: list[str] | None = None,
    milestone: str | None = None,
    body: str | None = None,
) -> dict[str, Any]:
    """F1: the ``gh issue list --json`` row shape (labels/milestone are
    gh's typed objects, not plain strings). ``body`` rides along when
    the sync's field list requests it (stage-1 plan D3.19)."""
    return {
        "number": number,
        "title": title,
        "state": state,
        "createdAt": created_at,
        "updatedAt": updated_at,
        "closedAt": closed_at,
        "labels": [{"name": name} for name in (labels or [])],
        "milestone": {"title": milestone} if milestone else None,
        "body": body,
    }


def issue_rest_json(
    *,
    number: int,
    title: str = "the title",
    state: str = "open",
    created_at: str = "2026-01-01T00:00:00Z",
    updated_at: str = "2026-01-02T00:00:00Z",
    closed_at: str | None = None,
    labels: list[str] | None = None,
    milestone: str | None = None,
    body: str | None = None,
    state_reason: str | None = None,
) -> dict[str, Any]:
    """F6: the REST ``/issues/<n>`` shape (html_url is the browsable
    URL; snake_case field names)."""
    return {
        "number": number,
        "title": title,
        "state": state,
        "created_at": created_at,
        "updated_at": updated_at,
        "closed_at": closed_at,
        "labels": [{"name": name} for name in (labels or [])],
        "milestone": {"title": milestone} if milestone else None,
        "body": body,
        "state_reason": state_reason,
        "html_url": f"https://github.com/D4id4los/taskboard/issues/{number}",
    }


def cli_json(*rows: dict[str, Any]) -> bytes:
    """F1: the pure-JSON stdout of a CLI ``--json`` subcommand (the
    generic array builder behind the enumeration reads)."""
    return json.dumps(list(rows)).encode()


def search_json(*rows: dict[str, Any]) -> bytes:
    """F1: a ``gh search issues --json`` stdout body."""
    return cli_json(*rows)


def comments_json(*bodies: str, start_id: int = 1) -> bytes:
    """F8: a REST ``/issues/<n>/comments`` page (array of comment
    objects with ``body`` and ``html_url``)."""
    url_prefix = "https://github.com/D4id4los/taskboard/issues/1#comment-"
    return json.dumps(
        [
            {
                "id": start_id + index,
                "body": body,
                "html_url": f"{url_prefix}{start_id + index}",
            }
            for index, body in enumerate(bodies)
        ]
    ).encode()


def milestones_json(*rows: dict[str, Any]) -> bytes:
    """F6: a REST ``/milestones`` page."""
    return json.dumps(list(rows)).encode()


def milestone_rest_json(
    *,
    number: int,
    title: str = "the milestone",
    description: str = "",
    state: str = "open",
    due_on: str | None = None,
    open_issues: int = 0,
    closed_issues: int = 0,
) -> dict[str, Any]:
    """F6: one REST milestone object."""
    return {
        "number": number,
        "title": title,
        "description": description,
        "state": state,
        "due_on": due_on,
        "open_issues": open_issues,
        "closed_issues": closed_issues,
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-02T00:00:00Z",
    }


def label_list_json(*names: str) -> bytes:
    """F1: a ``gh label list --json`` stdout body."""
    return json.dumps(
        [{"name": name, "color": "000000", "description": None} for name in names]
    ).encode()


def pr_view_json(
    *,
    number: int,
    title: str = "the title",
    state: str = "OPEN",
    head_ref_name: str = "feat/branch",
    base_ref_name: str = "main",
    head_ref_oid: str = "a" * 40,
    merge_state_status: str = "CLEAN",
    mergeable: str = "MERGEABLE",
) -> bytes:
    """``gh pr view --json`` with pr-watch.sh's field set (D2.1)."""
    return json.dumps(
        {
            "number": number,
            "title": title,
            "state": state,
            "headRefName": head_ref_name,
            "baseRefName": base_ref_name,
            "headRefOid": head_ref_oid,
            "mergeStateStatus": merge_state_status,
            "mergeable": mergeable,
            "url": f"https://github.com/D4id4los/taskboard/pull/{number}",
        }
    ).encode()


def pr_checks_json(*names: str) -> bytes:
    """``gh pr checks --json`` with pr-watch.sh's field set (D2.1)."""
    return json.dumps(
        [
            {"name": name, "state": "SUCCESS", "link": None, "startedAt": None, "completedAt": None}
            for name in names
        ]
    ).encode()


def pr_view_object(**fields: Any) -> bytes:
    """A single-object CLI read stdout (``gh pr view --json``); the
    caller supplies exactly the fields its carrier expects (F-P4)."""
    return json.dumps(dict(fields)).encode()


def ruleset_list_json(*rows: dict[str, Any]) -> bytes:
    """F-P7: the ``repos/<slug>/rulesets`` list rows (no ``rules`` key)."""
    return json.dumps(list(rows)).encode()


def ruleset_list_row(
    *,
    ruleset_id: int,
    enforcement: str = "active",
    target: str = "branch",
) -> dict[str, Any]:
    """One F-P7 list row: ``state`` is null in practice — the active
    flag is ``enforcement``."""
    return {
        "id": ruleset_id,
        "name": "the ruleset",
        "enforcement": enforcement,
        "target": target,
        "state": None,
        "source": "repository",
        "source_type": "Repository",
    }


def ruleset_detail_json(*, ruleset_id: int, contexts: list[str]) -> bytes:
    """F-P8: one ruleset detail. The measured rule set carries the four
    rule types; only ``required_status_checks`` carries contexts."""
    return json.dumps(
        {
            "id": ruleset_id,
            "name": "the ruleset",
            "enforcement": "active",
            "target": "branch",
            "conditions": {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}},
            "rules": [
                {"type": "deletion"},
                {"type": "non_fast_forward"},
                {
                    "type": "pull_request",
                    "parameters": {"required_approving_review_count": 1},
                },
                {
                    "type": "required_status_checks",
                    "parameters": {
                        "do_not_enforce_on_create": False,
                        "strict_required_status_checks_policy": True,
                        "required_status_checks": [
                            {"context": context, "integration_id": None} for context in contexts
                        ],
                    },
                },
            ],
        }
    ).encode()


def pr_list_json(*rows: Mapping[str, object]) -> bytes:
    """A ``gh pr list --json number,state,mergeStateStatus`` stdout body
    (the branch → PR fact, D11); an empty argument list is the no-PR
    shape."""
    return json.dumps(list(rows)).encode()


def pr_list_row(
    *, number: int, state: str = "OPEN", merge_state_status: str = "CLEAN"
) -> dict[str, Any]:
    """One ``gh pr list`` row in the field set ``collect`` requests."""
    return {"number": number, "state": state, "mergeStateStatus": merge_state_status}
