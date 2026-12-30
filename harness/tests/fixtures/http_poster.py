"""The ``HttpPoster`` fake: scripted replies and raised errors, calls recorded.

Every probe/backend test injects one :class:`ScriptedPoster`; no test in
the package touches the network (design §15). A scripted item is either
an :class:`~harness.llm.http_backend.HttpReply` or an exception instance
to raise (``OSError`` for transport refusals, ``TimeoutError`` for
timeouts).
"""

from collections.abc import Mapping
from dataclasses import dataclass, field

from harness.llm.http_backend import HttpReply


@dataclass(frozen=True)
class PosterCall:
    """One ``post`` invocation, recorded verbatim."""

    url: str
    body_bytes: bytes
    headers: dict[str, str]
    timeout_seconds: float


@dataclass
class ScriptedPoster:
    """Replies in script order; records every call."""

    scripted: list[HttpReply | Exception] = field(default_factory=list)
    calls: list[PosterCall] = field(default_factory=list)

    def post(
        self, url: str, body_bytes: bytes, headers: Mapping[str, str], timeout_seconds: float
    ) -> HttpReply:
        self.calls.append(
            PosterCall(
                url=url,
                body_bytes=body_bytes,
                headers=dict(headers),
                timeout_seconds=timeout_seconds,
            )
        )
        if not self.scripted:
            raise AssertionError("ScriptedPoster ran dry: script another reply")
        item = self.scripted.pop(0)
        if isinstance(item, Exception):
            raise item
        return item
