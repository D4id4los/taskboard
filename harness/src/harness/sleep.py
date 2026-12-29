"""The sleeper seam: wait-bearing code injects one, never sleeps bare.

The production :class:`SystemSleeper` defaults to :func:`time.sleep` and
composes over any injected sink; tests inject a recording sleeper
(``conftest.RecordingSleeper``) and assert the requested sequence. No
module in the package calls :func:`time.sleep` directly — a retry
backoff always arrives as a sleeper argument (D2.4/D2.18).
"""

import time
from collections.abc import Callable
from typing import Protocol


class Sleeper(Protocol):
    """The wait seam wait-bearing library code injects."""

    def sleep(self, seconds: float) -> None:
        """Pause for ``seconds``."""
        ...


class SystemSleeper:
    """The production sleeper: ``time.sleep`` through an injectable sink."""

    def __init__(self, sink: Callable[[float], None] | None = None) -> None:
        self._sink = sink if sink is not None else time.sleep

    def sleep(self, seconds: float) -> None:
        self._sink(seconds)
