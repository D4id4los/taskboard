"""The milestone verbs: REST lifecycle plus issue assignment (design §7).

``milestone_create`` is idempotent by title; an unknown title for
``issue_milestone_set`` is the typed refusal below, raised before any
write call.
"""

from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError


class MilestoneNotFound(HarnessError):
    """The named milestone does not exist — refused before any write (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, title: str) -> None:
        super().__init__("milestone not found")
        self.title = title


# --- write-verb argv builders (pure; D2.1's REST carriers, F6) ---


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
