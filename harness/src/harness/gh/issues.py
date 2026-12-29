"""The issue verbs: typed reads and guarded writes (design §7).

Writes are guarded before any ``gh`` call: the label validator first
(zero calls on a violation), search-before-create for
``issue_create``, the idempotency marker replay scan for the
comment-family writes. Bodies ride files, never argv elements. The gh
field spellings never leak past this module (D2.15).
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError
from harness.gh.client import GhClient, Transport


@dataclass(frozen=True)
class DuplicateCandidate:
    """One search-before-create hit."""

    number: int
    title: str
    similarity: float


class PossibleDuplicate(HarnessError):
    """``issue_create`` refused: similar open titles exist (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, candidates: tuple[DuplicateCandidate, ...]) -> None:
        super().__init__("possible duplicate issue")
        self.candidates = candidates


# --- typed rows (D2.15) ---


def _optional_str(row: Mapping[str, object], key: str) -> str | None:
    value = row.get(key)
    return value if isinstance(value, str) else None


def _optional_bool(row: Mapping[str, object], key: str) -> bool | None:
    value = row.get(key)
    return value if isinstance(value, bool) else None


def _required_int(row: Mapping[str, object], key: str) -> int:
    value = row.get(key)
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Transport(f"gh row field {key!r} is not an integer")


def _required_str(row: Mapping[str, object], key: str) -> str:
    value = row.get(key)
    if isinstance(value, str):
        return value
    raise Transport(f"gh row field {key!r} is not a string")


def _label_names(row: Mapping[str, object]) -> tuple[str, ...]:
    raw = row.get("labels", ())
    if not isinstance(raw, list):
        return ()
    names: list[str] = []
    for label in raw:
        if isinstance(label, dict):
            name = label.get("name")
            if isinstance(name, str):
                names.append(name)
    return tuple(names)


def _milestone_title(row: Mapping[str, object]) -> str | None:
    milestone = row.get("milestone")
    if isinstance(milestone, dict):
        title = milestone.get("title")
        if isinstance(title, str):
            return title
    return None


@dataclass(frozen=True)
class Issue:
    """One issue across both wire shapes (F1 CLI / F6 REST)."""

    number: int
    title: str
    state: str
    created_at: str | None = None
    updated_at: str | None = None
    closed_at: str | None = None
    labels: tuple[str, ...] = ()
    milestone: str | None = None
    body: str | None = None
    state_reason: str | None = None
    url: str | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Issue:
        """F1 field names (camelCase; ``url`` absent from list rows)."""
        return cls(
            number=_required_int(row, "number"),
            title=_required_str(row, "title"),
            state=_required_str(row, "state"),
            created_at=_optional_str(row, "createdAt"),
            updated_at=_optional_str(row, "updatedAt"),
            closed_at=_optional_str(row, "closedAt"),
            labels=_label_names(row),
            milestone=_milestone_title(row),
            body=_optional_str(row, "body"),
            state_reason=_optional_str(row, "stateReason"),
            url=_optional_str(row, "url"),
        )

    @classmethod
    def from_rest_json(cls, row: Mapping[str, object]) -> Issue:
        """F6 field names (snake_case; ``html_url`` is the browsable URL)."""
        return cls(
            number=_required_int(row, "number"),
            title=_required_str(row, "title"),
            state=_required_str(row, "state"),
            created_at=_optional_str(row, "created_at"),
            updated_at=_optional_str(row, "updated_at"),
            closed_at=_optional_str(row, "closed_at"),
            labels=_label_names(row),
            milestone=_milestone_title(row),
            body=_optional_str(row, "body"),
            state_reason=_optional_str(row, "state_reason"),
            url=_optional_str(row, "html_url"),
        )


@dataclass(frozen=True)
class Label:
    """One repository label row (F1's ``gh label list`` shape)."""

    name: str
    color: str | None = None
    description: str | None = None
    is_default: bool | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Label:
        return cls(
            name=_required_str(row, "name"),
            color=_optional_str(row, "color"),
            description=_optional_str(row, "description"),
            is_default=_optional_bool(row, "isDefault"),
        )


# --- read-argv builders (pure; D2.1's carrier table) ---


def issue_list_argv(*, state: str, limit: int) -> list[str]:
    return [
        "gh",
        "issue",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--state",
        state,
        "--limit",
        str(limit),
        "--json",
        "number,title,state,createdAt,updatedAt,closedAt,labels,milestone",
    ]


def issue_search_argv(query: str, *, limit: int) -> list[str]:
    return [
        "gh",
        "search",
        "issues",
        "--repo",
        REPOSITORY_SLUG,
        query,
        "--limit",
        str(limit),
        "--json",
        "number,title,state,updatedAt",
    ]


def issue_get_argv(number: int) -> list[str]:
    return ["gh", "api", "--include", f"repos/{REPOSITORY_SLUG}/issues/{number}"]


def label_list_argv() -> list[str]:
    return [
        "gh",
        "label",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--limit",
        "200",
        "--json",
        "name,color,description,isDefault",
    ]


def comments_page_argv(number: int, page: int, *, per_page: int) -> list[str]:
    return [
        "gh",
        "api",
        "--include",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/comments?per_page={per_page}&page={page}",
    ]


def _rows_of(payload: object, cause: str) -> list[dict[str, object]]:
    """The object rows of a CLI ``--json`` array, failing loudly on wire drift."""
    if not isinstance(payload, list):
        raise Transport(cause)
    rows: list[dict[str, object]] = []
    for row in payload:
        if not isinstance(row, dict):
            raise Transport(cause)
        rows.append(row)
    return rows


# --- read verbs (D2.1) ---


def issue_list(client: GhClient, *, state: str = "open", limit: int = 30) -> tuple[Issue, ...]:
    rows = _rows_of(
        client.call_json(issue_list_argv(state=state, limit=limit), write=False),
        "gh issue list stdout was not a JSON array of objects",
    )
    return tuple(Issue.from_cli_json(row) for row in rows)


def issue_search(client: GhClient, query: str, *, limit: int = 30) -> tuple[Issue, ...]:
    rows = _rows_of(
        client.call_json(issue_search_argv(query, limit=limit), write=False),
        "gh search issues stdout was not a JSON array of objects",
    )
    return tuple(Issue.from_cli_json(row) for row in rows)


def issue_get(client: GhClient, number: int) -> Issue:
    response = client.call(issue_get_argv(number), write=False)
    body = response.json_body
    if not isinstance(body, dict):
        raise Transport("gh api issue body was not a JSON object")
    return Issue.from_rest_json(body)


def label_list(client: GhClient) -> tuple[Label, ...]:
    rows = _rows_of(
        client.call_json(label_list_argv(), write=False),
        "gh label list stdout was not a JSON array of objects",
    )
    return tuple(Label.from_cli_json(row) for row in rows)


# --- write-verb argv builders (pure; D2.1's carrier table) ---


def issue_create_argv(request_path: Path) -> list[str]:
    """POST the rendered request file to the pinned repository's issues."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "POST",
        f"repos/{REPOSITORY_SLUG}/issues",
        "--input",
        str(request_path),
    ]


def issue_comment_argv(number: int, request_path: Path) -> list[str]:
    """POST the rendered comment file to issue ``number``."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "POST",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/comments",
        "--input",
        str(request_path),
    ]


def issue_patch_argv(number: int, request_path: Path) -> list[str]:
    """PATCH issue ``number`` (title/body edits, close, reopen)."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "PATCH",
        f"repos/{REPOSITORY_SLUG}/issues/{number}",
        "--input",
        str(request_path),
    ]


def label_set_argv(number: int, request_path: Path) -> list[str]:
    """PUT the absolute label set on issue ``number`` (set semantics)."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "PUT",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/labels",
        "--input",
        str(request_path),
    ]


def issue_milestone_set_argv(number: int, milestone_name: str) -> list[str]:
    """Assign the resolved milestone name to issue ``number`` (F7: gh's
    ``--milestone`` takes a name; the name is resolved before the call)."""
    return [
        "gh",
        "issue",
        "edit",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--milestone",
        milestone_name,
    ]


def issue_milestone_clear_argv(number: int) -> list[str]:
    """Clear issue ``number``'s milestone."""
    return [
        "gh",
        "issue",
        "edit",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--remove-milestone",
    ]
