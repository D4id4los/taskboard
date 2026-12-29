"""The milestone verbs: REST lifecycle plus issue assignment (design §7).

``milestone_create`` is idempotent by title (exact after ``.strip()``,
case-sensitive — GitHub titles are display strings, D2.2); an unknown
title for ``issue_milestone_set`` is the typed refusal below, raised
before any write call. There is no ``gh milestone`` subcommand (F6) —
the lifecycle rides the REST carrier with ``--include``.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError, Usage
from harness.gh.client import (
    GhClient,
    Transport,
    optional_int,
    optional_str,
    request_file,
    required_int,
    required_str,
    unlink_quietly,
)
from harness.gh.issues import issue_milestone_clear_argv, issue_milestone_set_argv


class MilestoneNotFound(HarnessError):
    """The named milestone does not exist — refused before any write (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, title: str) -> None:
        super().__init__("milestone not found")
        self.title = title


@dataclass(frozen=True)
class Milestone:
    """One milestone across the F6 REST shape."""

    number: int
    title: str
    description: str | None = None
    state: str = "open"
    due_on: str | None = None
    open_issues: int = 0
    closed_issues: int = 0

    @classmethod
    def from_rest_json(cls, row: Mapping[str, object]) -> Milestone:
        """Identity fields required (loud Transport on wire drift, D2.15's
        law); the secondary fields are lenient."""
        return cls(
            number=required_int(row, "number"),
            title=required_str(row, "title"),
            description=optional_str(row, "description"),
            state=optional_str(row, "state") or "open",
            due_on=optional_str(row, "due_on"),
            open_issues=optional_int(row, "open_issues"),
            closed_issues=optional_int(row, "closed_issues"),
        )


# --- read/write argv builders (pure; D2.1's REST carriers, F6) ---


def milestone_list_argv(*, state: str, page: int, per_page: int) -> list[str]:
    return [
        "gh",
        "api",
        "--include",
        f"repos/{REPOSITORY_SLUG}/milestones?state={state}&per_page={per_page}&page={page}",
    ]


def milestone_create_argv(request_path: Path) -> list[str]:
    """POST the rendered request file to the pinned repository's milestones."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "POST",
        f"repos/{REPOSITORY_SLUG}/milestones",
        "--input",
        str(request_path),
    ]


def milestone_patch_argv(number: int, request_path: Path) -> list[str]:
    """PATCH milestone ``number`` (field edits, close)."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "PATCH",
        f"repos/{REPOSITORY_SLUG}/milestones/{number}",
        "--input",
        str(request_path),
    ]


def _milestone_of(row: object) -> Milestone:
    if not isinstance(row, dict):
        raise Transport("milestone response was not a JSON object")
    return Milestone.from_rest_json(row)


def milestone_list(client: GhClient, *, state: str = "open") -> tuple[Milestone, ...]:
    """The repository's milestones, count-paged (F6)."""
    milestones: list[Milestone] = []
    page = 1
    while True:
        response = client.call(
            milestone_list_argv(state=state, page=page, per_page=client.policy.per_page),
            write=False,
        )
        rows = response.json_body
        if not isinstance(rows, list):
            raise Transport("milestones page was not a JSON array")
        milestones.extend(_milestone_of(row) for row in rows)
        if len(rows) < client.policy.per_page:
            return tuple(milestones)
        page += 1


def milestone_create(
    client: GhClient, title: str, *, description: str | None = None, due_on: str | None = None
) -> Milestone:
    """Idempotent by title (D2.2): an exact-after-strip, case-sensitive
    match over the existing milestones returns it with zero write calls;
    no match posts once."""
    for existing in milestone_list(client, state="all"):
        if existing.title == title.strip():
            return existing
    payload: dict[str, object] = {"title": title}
    if description is not None:
        payload["description"] = description
    if due_on is not None:
        payload["due_on"] = due_on
    request_path = request_file(client, payload)
    try:
        response = client.call(milestone_create_argv(request_path), write=True)
    finally:
        unlink_quietly(request_path)
    return _milestone_of(response.json_body)


def milestone_edit(
    client: GhClient,
    number: int,
    *,
    title: str | None = None,
    description: str | None = None,
    due_on: str | None = None,
) -> Milestone:
    """PATCH the given fields (at least one — the verb is not a probe)."""
    payload: dict[str, object] = {}
    if title is not None:
        payload["title"] = title
    if description is not None:
        payload["description"] = description
    if due_on is not None:
        payload["due_on"] = due_on
    if not payload:
        raise Usage("milestone edit requires a field to change")
    request_path = request_file(client, payload)
    try:
        response = client.call(milestone_patch_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    return _milestone_of(response.json_body)


def milestone_close(client: GhClient, number: int) -> Milestone:
    """PATCH ``{"state": "closed"}``."""
    request_path = request_file(client, {"state": "closed"})
    try:
        response = client.call(milestone_patch_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    return _milestone_of(response.json_body)


def issue_milestone_set(client: GhClient, number: int, title: str | None) -> None:
    """Assign (or, with ``None``, clear) one issue's milestone.

    The name is resolved over the milestone list first (D2.2), so gh
    only ever sees a verified name; an unknown title is the typed
    refusal before any write call — the resolution read has happened,
    zero WRITE calls.
    """
    if title is None:
        client.call_ok(issue_milestone_clear_argv(number), write=True)
        return
    for existing in milestone_list(client, state="all"):
        if existing.title == title.strip():
            client.call_ok(issue_milestone_set_argv(number, existing.title), write=True)
            return
    client.log_refusal("issue_milestone_set", "MilestoneNotFound", {"title": title})
    raise MilestoneNotFound(title)
