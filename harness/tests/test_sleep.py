"""The sleeper seam: waits are injected, never slept for real (D2.18)."""

from harness.sleep import Sleeper, SystemSleeper


def test_system_sleeper_routes_through_injected_sink() -> None:
    waits: list[float] = []
    sleeper: Sleeper = SystemSleeper(sink=waits.append)
    sleeper.sleep(2.0)
    sleeper.sleep(4.0)
    assert waits == [2.0, 4.0]
