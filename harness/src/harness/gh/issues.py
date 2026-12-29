"""The issue verbs: typed reads and guarded writes (design §7).

Writes are guarded before any ``gh`` call: the label validator first
(zero calls on a violation), search-before-create for
``issue_create``, the idempotency marker replay scan for the
comment-family writes. Bodies ride files, never argv elements.
"""

from dataclasses import dataclass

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
