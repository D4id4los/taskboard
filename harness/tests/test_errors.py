"""The exit-code contract (design §5) at its lowest layer: the mapping."""

import pytest

from harness.errors import (
    HarnessError,
    Outcome,
    Refused,
    Tooling,
    Usage,
    exit_code_for,
)


@pytest.mark.parametrize(
    ("error", "expected"),
    [
        (Usage(), 4),
        (Refused("guard"), 3),
        (Tooling("cause"), 5),
        (HarnessError(), 5),
    ],
)
def test_every_typed_error_maps_to_its_exit_code(error: HarnessError, expected: int) -> None:
    assert exit_code_for(error) == expected


def test_exit_contract_table_is_complete() -> None:
    # Every outcome slot (0/1/2) plus every typed error slot (3/4/5)
    # covers the whole contract exactly once over: the README's table is
    # proven by construction.
    outcomes = list(Outcome)
    errors: list[HarnessError] = [HarnessError(), Usage(), Refused("r"), Tooling("c")]
    codes = {exit_code_for(o) for o in outcomes}
    codes |= {exit_code_for(e) for e in errors}
    assert codes == {0, 1, 2, 3, 4, 5}
