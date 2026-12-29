"""The issue verbs: typed reads and guarded writes (design §7).

Writes are guarded before any ``gh`` call: the label validator first
(zero calls on a violation), search-before-create for
``issue_create``, the idempotency marker replay scan for the
comment-family writes. Bodies ride files, never argv elements.
"""

from dataclasses import dataclass
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError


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
