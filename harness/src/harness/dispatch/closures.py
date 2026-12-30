"""The at-merge issue closures (design §13 ``dispatch finish``,
stage-1 plan §11, decisions D17, D18).

The grammar is GitHub's documented close-keyword list, house-pinned
(D17): a body **line** matches when it contains, case-insensitively and
on word boundaries, ``close[sd]?`` / ``fix(es|ed)?`` / ``resolve[sd]?``
followed by ``#<number>``; per line every match is collected in order,
deduplicated across the body, first-occurrence order preserved. A bare
``#<n>``, a keyword without a number, or a longer word merely containing
these as substrings (``closure``, ``refix``) never matches.

The closure loop acts only on numbers the grammar matched:
``issue_close`` posts the evidence comment BEFORE the state change and
is marker-idempotent on replay (chunk 2's guarded verb — the evidence
first, zero writes on the second pass).
"""

from __future__ import annotations

import re
from dataclasses import dataclass

from harness.gh.client import GhClient
from harness.gh.issues import issue_close
from harness.gh.pulls import pull_body

#: The close-keyword grammar (D17): word-bounded keyword, one ``#``,
#: one or more digits. The match runs per line; all matches collected.
CLOSE_KEYWORD_PATTERN = re.compile(
    r"\b(close[sd]?|fix(es|ed)?|resolve[sd]?)\s+#(?P<number>\d+)\b",
    re.IGNORECASE,
)


@dataclass(frozen=True)
class ClosureOutcome:
    """One number's receipt: the evidence comment's id (the replay's
    existing comment reads back through the marker scan)."""

    number: int
    comment_id: int


def close_numbers_of(body: str) -> tuple[int, ...]:
    """The grammar over a PR body: every matched number, deduplicated,
    first-occurrence order preserved (D17)."""
    numbers: list[int] = []
    for line in body.splitlines():
        for match in CLOSE_KEYWORD_PATTERN.finditer(line):
            number = int(match.group("number"))
            if number not in numbers:
                numbers.append(number)
    return tuple(numbers)


def evidence_comment(pr: int, pr_url: str, merge_sha: str, run_id: str) -> str:
    """The evidence text an at-merge closure carries (the plan §11:
    the PR number, its URL, the merge commit sha and the run id)."""
    return (
        f"Closed by the harness dispatch pipeline at the merge of PR #{pr}"
        f" ({pr_url}), merge commit {merge_sha}, run {run_id}.\n"
    )


def run_closures(
    client: GhClient,
    *,
    pr: int,
    pr_url: str,
    merge_sha: str,
    run_id: str,
) -> tuple[ClosureOutcome, ...]:
    """Read the PR body fresh (P6), close every matched number through
    the guarded ``issue_close`` (evidence comment first)."""
    body = pull_body(client, pr)
    outcomes: list[ClosureOutcome] = []
    for number in close_numbers_of(body):
        ref = issue_close(client, number, evidence_comment(pr, pr_url, merge_sha, run_id))
        outcomes.append(ClosureOutcome(number=number, comment_id=ref.id))
    return tuple(outcomes)


__all__ = [
    "CLOSE_KEYWORD_PATTERN",
    "ClosureOutcome",
    "close_numbers_of",
    "evidence_comment",
    "run_closures",
]
