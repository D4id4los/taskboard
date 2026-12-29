"""The clock seam: injected time, never a wall-clock read under test."""

from datetime import UTC, datetime

from harness.clock import FrozenClock, SystemClock


def test_frozen_clock_returns_the_injected_instant() -> None:
    instant = datetime(2026, 12, 29, 12, 30, 0, tzinfo=UTC)
    clock = FrozenClock(instant)
    assert clock.now() == instant


def test_system_clock_returns_utc_aware() -> None:
    # Structure, not the value: the seam must stamp UTC-aware instants.
    assert SystemClock().now().tzinfo == UTC
