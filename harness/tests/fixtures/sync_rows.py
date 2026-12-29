"""Sync fixtures (stage-1 plan D3.19): one gh child call per batch.

gh's ``--limit`` aggregates the server-side pagination inside a single
subprocess (the chunk-2 list verbs already rely on this), so a
``sync()`` invocation scripts exactly one ``cli_json(*rows)`` result;
the recorded argv pins the mode (full dumps carry no ``--search``,
incremental ones the inclusive ``updated:>=`` qualifier).
"""

from typing import Any

from fixtures.gh_json import cli_json, issue_cli_json
from harness.runner import FakeResult


def sync_row(**kwargs: Any) -> dict[str, Any]:
    """One F1 sync row; ``body`` rides along (fact 3)."""
    return issue_cli_json(**kwargs)


def full_dump(*rows: dict[str, Any]) -> FakeResult:
    """The one child call of a full-dump sync batch."""
    return FakeResult(returncode=0, stdout=cli_json(*rows))


def incremental(*rows: dict[str, Any]) -> FakeResult:
    """The one child call of an incremental sync batch."""
    return FakeResult(returncode=0, stdout=cli_json(*rows))
