"""The milestone verbs: REST lifecycle plus issue assignment (design §7).

``milestone_create`` is idempotent by title; an unknown title for
``issue_milestone_set`` is the typed refusal below, raised before any
write call.
"""

from harness.errors import ExitCode, HarnessError


class MilestoneNotFound(HarnessError):
    """The named milestone does not exist — refused before any write (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, title: str) -> None:
        super().__init__("milestone not found")
        self.title = title
