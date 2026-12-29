"""The ``gh`` transport client: classification, retry, logging (design §7).

One classifier over a :class:`harness.runner.RunResult` per call —
structured HTTP artifacts from ``--include`` (the status line and the
header block), never gh's stderr text. Transport failures and 5xx
back off through the injected :class:`harness.sleep.Sleeper`; a rate
limit and other 4xx are typed and never retried. Every attempt logs one
``gh.read``/``gh.write`` event.
"""

from datetime import UTC, datetime

from harness.errors import ExitCode, HarnessError


class Transport(HarnessError):
    """The child produced no structured artifact — could not check (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, cause: str) -> None:
        super().__init__(cause)
        self.cause = cause


class HttpError(HarnessError):
    """A typed HTTP failure from ``--include``'s status line (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, status: int) -> None:
        super().__init__(f"HTTP {status}")
        self.status = status


class RateLimited(HarnessError):
    """``X-RateLimit-Remaining: 0`` — typed, never retried (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, reset_at: datetime) -> None:
        super().__init__(f"rate limited until {reset_at.isoformat()}")
        self.reset_at = reset_at


def _reset_at_from_epoch(epoch: int) -> datetime:
    return datetime.fromtimestamp(epoch, tz=UTC)
