"""The ``ChatClient`` fake (stage-1 plan D2): the LLM is always the fake.

Replays scripted :class:`~harness.llm.client.Completion` values (or
exception instances) in order and records every call's full argument
tuple, so tests assert what was asked, in what order, how often.
"""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field

from harness.llm.client import Completion, Message


@dataclass(frozen=True)
class ChatCall:
    """One ``complete`` invocation, recorded verbatim."""

    messages: tuple[Message, ...]
    model: str
    json_mode: bool
    response_schema: Mapping[str, object] | None


@dataclass
class FakeChatClient:
    """Replays scripted completions/errors in order; records every call."""

    scripted: list[Completion | Exception] = field(default_factory=list)
    calls: list[ChatCall] = field(default_factory=list)

    def complete(
        self,
        messages: Sequence[Message],
        *,
        model: str,
        json_mode: bool = False,
        response_schema: Mapping[str, object] | None = None,
    ) -> Completion:
        self.calls.append(
            ChatCall(
                messages=tuple(messages),
                model=model,
                json_mode=json_mode,
                response_schema=response_schema,
            )
        )
        if not self.scripted:
            raise AssertionError("FakeChatClient ran dry: script another completion")
        item = self.scripted.pop(0)
        if isinstance(item, Exception):
            raise item
        return item
