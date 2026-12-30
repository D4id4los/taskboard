"""``watch-merge`` (D10): poll to MERGED/CLOSED; never merge.

The poll read is ``gh pr view <n> --json state,mergeCommit`` — the
script's document carries no ``mergeCommit`` (backlog #2416) and a PR's
lifecycle state is not a check state, so the script contract remains
the sole *check-state* source. The loop sleeps through the injected
:class:`harness.sleep.Sleeper` and reads the deadline once through the
injected :class:`harness.clock.Clock`. No write call exists in the
loop.
"""

from dataclasses import dataclass
from datetime import timedelta

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError
from harness.gh.client import GhClient, Transport, required_str
from harness.sleep import Sleeper

#: Design §10's interval; the timeout default covers a rebase merge
#: (which confirms within seconds) with wide margin for API lag.
WATCH_INTERVAL_SECONDS = 60
WATCH_TIMEOUT_SECONDS = 600


@dataclass(frozen=True)
class MergeOutcome:
    """The terminal poll result: MERGED with its merge commit, or not."""

    merged: bool
    merge_commit_sha: str | None


class WatchTimedOut(HarnessError):
    """The watch window elapsed without a terminal state (exit 2).

    For :func:`harness.pr.merge.pr_merge`'s confirmation this means the
    merge was accepted but unconfirmed — the orchestrator re-enters at
    ``watching`` (design §13)."""

    exit_code = ExitCode.PENDING

    def __init__(self, state: str) -> None:
        super().__init__(f"watch-merge timed out in state {state}")
        self.state = state


def merge_state_argv(number: int) -> list[str]:
    """The poll read's argv (D10)."""
    return [
        "gh",
        "pr",
        "view",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--json",
        "state,mergeCommit",
    ]


def _merge_commit_of(payload: dict[str, object]) -> str | None:
    """F-P5's wire shape: ``{"oid": …}`` for a merged PR, null
    otherwise; a dict without a string oid is wire drift."""
    raw = payload.get("mergeCommit")
    if isinstance(raw, dict):
        return required_str(raw, "oid")
    return None


def pr_watch_merge(
    client: GhClient,
    pr: int,
    *,
    interval_seconds: int,
    timeout_seconds: int,
    sleeper: Sleeper,
    clock: Clock,
) -> MergeOutcome:
    """Poll until ``MERGED`` or ``CLOSED``; raise :class:`WatchTimedOut`
    (with the last observed state) when the deadline crosses first."""
    deadline = clock.now() + timedelta(seconds=timeout_seconds)
    while True:
        payload = client.call_json(merge_state_argv(pr), write=False)
        if not isinstance(payload, dict):
            raise Transport("gh pr view stdout was not a JSON object")
        state = required_str(payload, "state")
        if state == "MERGED":
            return MergeOutcome(merged=True, merge_commit_sha=_merge_commit_of(payload))
        if state == "CLOSED":
            return MergeOutcome(merged=False, merge_commit_sha=None)
        if clock.now() >= deadline:
            raise WatchTimedOut(state)
        sleeper.sleep(interval_seconds)
