"""The clock seam: time is always injected, never read inline.

Library code stamps every timestamp through a :class:`Clock`; tests pin
a :class:`FrozenClock` and the production wiring passes a
:class:`SystemClock`. No other module in the package reads the wall
clock.
"""

from datetime import UTC, datetime
from typing import Protocol


class Clock(Protocol):
    """The single time seam of the whole package."""

    def now(self) -> datetime:
        """Return the current UTC-aware instant."""
        ...


class SystemClock:
    """The production clock: UTC-aware wall time."""

    def now(self) -> datetime:
        return datetime.now(UTC)


class FrozenClock:
    """The test clock: returns the one injected instant, forever."""

    def __init__(self, instant: datetime) -> None:
        self._instant = instant

    def now(self) -> datetime:
        return self._instant
