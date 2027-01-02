"""The pull read verbs: the two typed reads chunk 5 builds on (D2.14).

Both ride the plain CLI ``--json`` carriers with pr-watch.sh's field
sets. A read failure is the bounded-retry Transport — never
pr-watch.sh's treat-failure-as-empty conflation
(scripts/pr-watch.sh:104-106): the harness reports could-not-check
instead of an empty check set, per the lane-watch law.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.gh.client import (
    GhClient,
    Transport,
    optional_str,
    required_int,
    required_str,
    rows_of,
)

_PULL_VIEW_FIELDS = (
    "number,title,state,headRefName,baseRefName,headRefOid,mergeStateStatus,mergeable,url"
)
_PULL_CHECKS_FIELDS = "name,state,link,startedAt,completedAt"


def pull_get_argv(ref: int | str) -> list[str]:
    """``gh pr view``'s positional accepts a number or a branch ref
    (D11's widening): the read verbs serve both callers unchanged."""
    return [
        "gh",
        "pr",
        "view",
        str(ref),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        _PULL_VIEW_FIELDS,
    ]


def pull_checks_argv(number: int) -> list[str]:
    return [
        "gh",
        "pr",
        "checks",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        _PULL_CHECKS_FIELDS,
    ]


@dataclass(frozen=True)
class Pull:
    """One pull request row (pr-watch.sh:101-102's field set)."""

    number: int
    title: str
    state: str
    head_ref_name: str
    base_ref_name: str
    head_ref_oid: str
    merge_state_status: str
    mergeable: str
    url: str | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Pull:
        """Identity fields required (loud Transport on wire drift,
        D2.15's law); the ref/status fields are lenient — gh legitimately
        reports null while a merge is undecided."""
        return cls(
            number=required_int(row, "number"),
            title=required_str(row, "title"),
            state=optional_str(row, "state") or "",
            head_ref_name=optional_str(row, "headRefName") or "",
            base_ref_name=optional_str(row, "baseRefName") or "",
            head_ref_oid=optional_str(row, "headRefOid") or "",
            merge_state_status=optional_str(row, "mergeStateStatus") or "",
            mergeable=optional_str(row, "mergeable") or "",
            url=optional_str(row, "url"),
        )


@dataclass(frozen=True)
class Check:
    """One required-check row (pr-watch.sh:104-106's field set)."""

    name: str
    state: str
    link: str | None = None
    started_at: str | None = None
    completed_at: str | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Check:
        """Name and state required (loud Transport on wire drift); the
        timestamps and link are lenient."""
        return cls(
            name=required_str(row, "name"),
            state=required_str(row, "state"),
            link=optional_str(row, "link"),
            started_at=optional_str(row, "startedAt"),
            completed_at=optional_str(row, "completedAt"),
        )


def pull_get(client: GhClient, ref: int | str) -> Pull:
    payload = client.call_json(pull_get_argv(ref), write=False)
    if not isinstance(payload, dict):
        raise Transport("gh pr view stdout was not a JSON object")
    return Pull.from_cli_json(payload)


_PULL_LIST_LIMIT = 200


def pull_list_argv(branch: str) -> list[str]:
    """``gh pr list`` for one head branch (chunk 9's scheduler read,
    #2391): a list read succeeds empty when the branch holds no merged
    PR — the existence fact a ``pr view`` read cannot give, since a
    missing PR and a broken read both exit nonzero there."""
    return [
        "gh",
        "pr",
        "list",
        "--head",
        branch,
        "--state",
        "merged",
        "--limit",
        str(_PULL_LIST_LIMIT),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        "number",
    ]


def branch_has_merged_pull(client: GhClient, branch: str) -> bool:
    """Whether the branch holds a MERGED pull request. The read is
    three-valued by construction: rows mean merged, an empty list means
    none, and a broken read raises Transport — never conflated with
    either (the lane-watch law: red is not could-not-check)."""
    rows = rows_of(
        client.call_json(pull_list_argv(branch), write=False),
        "gh pr list stdout was not a JSON array of objects",
    )
    return bool(rows)


def pull_body_argv(number: int) -> list[str]:
    """The body read's argv (stage-1 plan D18): the gh field spelling
    stays in the gh layer, so ``dispatch/`` never sees it."""
    return [
        "gh",
        "pr",
        "view",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        "body",
    ]


def pull_body(client: GhClient, number: int) -> str:
    """The PR body text (D18): a null body reads as the empty string —
    the caller decides what emptiness means."""
    payload = client.call_json(pull_body_argv(number), write=False)
    if not isinstance(payload, dict):
        raise Transport("gh pr view stdout was not a JSON object")
    body = optional_str(payload, "body")
    return body if body is not None else ""


def pull_checks(client: GhClient, number: int) -> tuple[Check, ...]:
    rows = rows_of(
        client.call_json(pull_checks_argv(number), write=False),
        "gh pr checks stdout was not a JSON array of objects",
    )
    return tuple(Check.from_cli_json(row) for row in rows)


def pr_close_argv(number: int) -> list[str]:
    """The close carrier's argv (stage-1 chunk-2 plan D13): the batch
    PR's close deletes its branch, and a comment never rides argv (the
    package's rule) — this chunk closes comment-less, the finalize
    comment is chunk 3's template."""
    return [
        "gh",
        "pr",
        "close",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--delete-branch",
    ]


def pr_comment_argv(number: int, body_path: Path) -> list[str]:
    """The comment carrier's argv (stage-1 chunk-3 plan D17): the body
    rides ``--body-file`` — the file's PATH is argv data, the comment
    text never is."""
    return [
        "gh",
        "pr",
        "comment",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--body-file",
        str(body_path),
    ]


_MERGED_PULLS_FIELDS = "number,mergedAt,headRefOid"


def merged_pulls_argv(limit: int) -> list[str]:
    """Recent merges into ``main`` (stage-1 chunk-4 plan D3, §4)."""
    return [
        "gh",
        "pr",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--state",
        "merged",
        "--base",
        "main",
        "--limit",
        str(limit),
        "--json",
        _MERGED_PULLS_FIELDS,
    ]


def merged_pulls(client: GhClient, *, limit: int = 100) -> tuple[tuple[int, datetime], ...]:
    """Recent merged pull requests into ``main`` as ``(pr, merged_at)``
    pairs in wire order (newest first).

    A row without an integer ``number`` or an aware ISO ``mergedAt``
    raises :class:`Transport` — wire drift is loud, never guessed
    (stage-1 chunk-4 plan D3). Kept free of ``queue/`` imports so
    ``queue/facts.py`` maps these pairs onto :class:`MergeEvent`.
    """
    rows = rows_of(
        client.call_json(merged_pulls_argv(limit), write=False),
        "gh pr list stdout was not a JSON array of objects",
    )
    events: list[tuple[int, datetime]] = []
    for row in rows:
        number = required_int(row, "number")
        raw_merged = required_str(row, "mergedAt")
        try:
            moment = datetime.fromisoformat(raw_merged)
        except ValueError as error:
            raise Transport(f"gh pr row mergedAt is not ISO: {error}") from error
        if moment.tzinfo is None:
            raise Transport("gh pr row mergedAt is naive")
        events.append((number, moment))
    return tuple(events)
