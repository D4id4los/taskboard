"""Clock fakes beyond :class:`harness.clock.FrozenClock`.

``AdvancingClock`` serves the poll loops (``watch-merge``): a
``FrozenClock`` cannot express a deadline crossing, and a wall clock is
banned. Every ``now()`` returns the current instant, then advances by
the injected step — deterministic, no wall clock touched.
"""

from datetime import datetime, timedelta


class AdvancingClock:
    """A ``Clock`` that steps forward by ``step`` on every ``now()``."""

    def __init__(self, instant: datetime, step: timedelta) -> None:
        self._instant = instant
        self._step = step

    def now(self) -> datetime:
        current = self._instant
        self._instant += self._step
        return current
